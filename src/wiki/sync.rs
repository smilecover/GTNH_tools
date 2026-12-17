use super::{Page, TOPICS, now, parse, web};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub struct Catalog {
    pub pages: Vec<Page>,
    pub notices: Vec<String>,
    pub extra: Vec<super::follow::Guide>,
}

fn file(index: usize) -> Result<PathBuf> {
    let path = crate::library::settings_file()?.with_file_name("wiki");
    Ok(path.join(format!("{}.json", TOPICS[index].en)))
}

impl Catalog {
    pub fn load() -> Self {
        let pages = (0..TOPICS.len())
            .map(|i| {
                file(i)
                    .ok()
                    .and_then(|p| fs::read(p).ok())
                    .and_then(|data| serde_json::from_slice(&data).ok())
                    .unwrap_or_default()
            })
            .collect();
        Self {
            pages,
            notices: vec![],
            extra: super::follow::load().unwrap_or_default(),
        }
    }
}

fn save(index: usize, page: &Page) -> Result<()> {
    let path = file(index)?;
    let dir = path.parent().context("缓存位置无效")?;
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(&serde_json::to_vec(page)?)?;
    temp.persist(path)?;
    Ok(())
}

pub(super) fn read(index: usize, source: String) -> Result<Page> {
    let bytes = web::fetch(&source, 6_000_000)?;
    parse::page(index, std::str::from_utf8(&bytes)?, source)
}

pub fn refresh(force: bool) -> Catalog {
    let mut catalog = Catalog::load();
    let mut verification = false;
    for (i, topic) in TOPICS.iter().enumerate() {
        let current = &catalog.pages[i];
        if !force && now().saturating_sub(current.updated) < 43200 {
            continue;
        }
        let mut result = if verification {
            Err(anyhow::anyhow!("中文站要求浏览器验证"))
        } else {
            read(i, topic.chinese())
        };
        if let Err(e) = &result {
            verification |= e.to_string().contains("403");
            if current.source.contains("huijiwiki.com") || current.source == "浏览器导入" {
                catalog
                    .notices
                    .push(format!("{} 保留原缓存，{e}", topic.title));
                continue;
            }
            result = read(i, topic.english());
        }
        match result.and_then(|p| {
            save(i, &p)?;
            Ok(p)
        }) {
            Ok(p) => catalog.pages[i] = p,
            Err(e) => catalog.notices.push(format!("{} 未同步，{e}", topic.title)),
        }
    }
    super::follow::update(&mut catalog, force);
    catalog
}

pub fn import(index: usize, path: &Path) -> Result<Page> {
    ensure!(
        fs::metadata(path)?.len() <= 12_000_000,
        "请选择小于 12 MB 的维基 HTML 页面"
    );
    let page = parse::page(index, &fs::read_to_string(path)?, "浏览器导入".into())?;
    save(index, &page)?;
    Ok(page)
}
