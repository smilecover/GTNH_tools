use super::{Item, Page, now, web};
use anyhow::{Result, ensure};
use scraper::{ElementRef, Html, Selector};

fn text(node: ElementRef<'_>) -> String {
    node.text()
        .flat_map(|t| t.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("固定的页面选择器")
}

pub fn page(index: usize, html: &str, source: String) -> Result<Page> {
    let doc = Html::parse_document(html);
    let root = doc
        .select(&selector(".mw-parser-output, #mw-content-text, article"))
        .next()
        .ok_or_else(|| anyhow::anyhow!("没有找到维基正文，可能需要浏览器验证"))?;
    let mut items = vec![];
    if index <= 1 {
        for table in root.select(&selector("table")) {
            let row_selector = selector("tr");
            let mut rows = table.select(&row_selector);
            let Some(header) = rows.next() else { continue };
            let headings = text(header).to_lowercase();
            let matches = if index == 0 {
                headings.contains("description") || headings.contains("模组")
            } else {
                headings.contains("scope") || headings.contains("范围") || headings.contains("作者")
            };
            if !matches {
                continue;
            }
            for row in rows {
                if let Some(item) = table_item(index, row) {
                    items.push(item);
                }
            }
            // 英文模组页后面的表格是已弃用列表。
            if index == 0 && !items.is_empty() {
                break;
            }
        }
        if index == 0 && items.is_empty() {
            items = cards(root);
        }
        items.retain(|item| !item.name.is_empty() && item.name.len() < 180);
        ensure!(items.len() >= 2, "未识别到完整推荐列表");
    }
    let lines: Vec<_> = root
        .select(&selector("h2,h3,h4,p,li,pre"))
        .map(text)
        .filter(|line| !line.is_empty() && line.len() < 4096)
        .take(1800)
        .collect();
    ensure!(index < 2 || lines.len() >= 4, "没有识别到有效指南");
    Ok(Page {
        source,
        updated: now(),
        items,
        lines,
    })
}

fn table_item(index: usize, row: ElementRef<'_>) -> Option<Item> {
    let cells: Vec<_> = row
        .child_elements()
        .filter(|c| matches!(c.value().name(), "td" | "th"))
        .collect();
    if cells.len() < 3 {
        return None;
    }
    let name = text(*cells.get(index)?);
    let links = if index == 0 { cells[0] } else { *cells.last()? };
    let urls: Vec<_> = links
        .select(&selector("a[href]"))
        .filter_map(|a| web::url(a.attr("href")?))
        .collect();
    let link = urls
        .iter()
        .find(|u| u.domain() == Some("github.com"))
        .or(urls.first())?
        .to_string();
    let detail = if index == 0 {
        &cells[1..]
    } else {
        &cells[2..cells.len() - 1]
    };
    let details = detail
        .iter()
        .map(|c| text(*c))
        .collect::<Vec<_>>()
        .join("  ");
    Some(Item {
        name,
        details,
        link,
    })
}

// 中文站将部分模组排成卡片，沿链接向上查找包含适用端说明的最小条目。
fn cards(root: ElementRef<'_>) -> Vec<Item> {
    let mut result = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for a in root.select(&selector("a[href]")) {
        let Some(link) = a.attr("href").and_then(web::url) else {
            continue;
        };
        if !matches!(
            link.domain(),
            Some("github.com" | "modrinth.com" | "www.curseforge.com")
        ) {
            continue;
        }
        for card in a.ancestors().filter_map(ElementRef::wrap).take(9) {
            let details = text(card);
            if details.len() > 3600 {
                break;
            }
            if !details.contains("客户端") && !details.contains("服务端") {
                continue;
            }
            if seen.insert(card.id()) {
                let name = card
                    .text()
                    .map(str::trim)
                    .find(|t| t.len() > 1)
                    .unwrap_or_default();
                result.push(Item {
                    name: name.into(),
                    details,
                    link: link.to_string(),
                });
            }
            break;
        }
    }
    result
}
