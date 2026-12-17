//! 额外订阅仅同步可阅读的正文，不生成下载或配置操作。
use super::{Catalog, Page, TOPICS, now, sync, web};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::PathBuf};

#[derive(Serialize, Deserialize)]
pub struct Guide {
    pub url: String,
    pub page: Page,
}

fn path() -> Result<PathBuf> {
    Ok(crate::library::settings_file()?
        .with_file_name("wiki")
        .join("subscriptions.json"))
}

pub fn load() -> Result<Vec<Guide>> {
    let path = path()?;
    if !path.try_exists()? {
        return Ok(vec![]);
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

pub fn save(guides: &[Guide]) -> Result<()> {
    let path = path()?;
    let dir = path.parent().context("缓存目录不可用")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(&serde_json::to_vec(guides)?)?;
    tmp.persist(path)?;
    Ok(())
}

fn normalize(link: &str) -> Result<String> {
    let mut url = web::url(link.trim()).context("请粘贴以 https 开头的完整页面链接")?;
    ensure!(
        matches!(
            url.domain(),
            Some("gtnh.huijiwiki.com" | "wiki.gtnewhorizons.com")
        ) && url.path().starts_with("/wiki/")
            && url.path().len() > 6,
        "只支持 GTNH 中英文维基 /wiki/ 下的文章。"
    );
    url.set_fragment(None);
    url.set_query(None);
    Ok(url.to_string())
}

pub fn add(link: &str) -> Result<Vec<Guide>> {
    let url = normalize(link)?;
    let mut list = load()?;
    ensure!(
        !list.iter().any(|guide| guide.url == url),
        "已经订阅这个页面"
    );
    list.push(Guide {
        url,
        page: Page::default(),
    });
    save(&list)?;
    Ok(list)
}

pub(super) fn update(data: &mut Catalog, force: bool) {
    if data.extra.is_empty() {
        return;
    }
    let mut changed = false;
    for guide in &mut data.extra {
        if !force && now().saturating_sub(guide.page.updated) < 43200 {
            continue;
        }
        match normalize(&guide.url).and_then(|url| sync::read(TOPICS.len(), url)) {
            Ok(page) => {
                guide.page = page;
                changed = true;
            }
            Err(e) => data.notices.push(format!("{} 同步失败，{e}", guide.url)),
        }
    }
    if changed && let Err(e) = save(&data.extra) {
        data.notices.push(e.to_string());
    }
}

#[test]
fn only_wiki_articles_can_be_added() {
    assert!(normalize("https://gtnh.huijiwiki.com/wiki/首页#内容").is_ok());
    assert!(normalize("https://example.org/wiki/test").is_err());
    assert!(normalize("https://gtnh.huijiwiki.com/api.php").is_err());
}
