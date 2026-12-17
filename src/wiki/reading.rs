//! 离线阅读只存正文，不参与模组、配置和订阅的同步。
use super::{Catalog, TOPICS, web};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const HOME: &str = "https://gtnh.huijiwiki.com/wiki/首页";

pub fn internal(link: &str) -> bool {
    web::url(link).is_some_and(|url| url.domain() == Some("gtnh.huijiwiki.com"))
}

pub fn search(input: &str) -> Result<String> {
    let query = input.trim();
    ensure!(!query.is_empty(), "请先输入要搜索的词条");
    if query.contains("://") {
        ensure!(internal(query), "这里只支持 GTNH 中文维基链接");
        return Ok(query.into());
    }
    let mut url = url::Url::parse("https://gtnh.huijiwiki.com/wiki/Special:Search")?;
    url.query_pairs_mut().append_pair("search", query);
    Ok(url.into())
}

#[derive(Serialize, Deserialize)]
pub struct Article {
    pub title: String,
    pub url: String,
    pub text: String,
}

impl Article {
    fn parse(data: &[u8]) -> Result<Self> {
        ensure!(data.len() <= 4_000_000, "正文超过 4 MB，无法保存");
        let mut page: Self = serde_json::from_slice(data).context("请等待文章加载完成后再保存")?;
        let mut url = web::url(&page.url).context("无法识别当前页面")?;
        ensure!(
            internal(&page.url)
                && url.path().starts_with("/wiki/")
                && url.path().len() > 6
                && !url.path().starts_with("/wiki/Special:")
                && !page.title.trim().is_empty()
                && !page.text.trim().is_empty(),
            "请打开中文维基文章，完成网站验证后再保存"
        );
        url.set_fragment(None);
        url.set_query(None);
        page.url = url.into();
        Ok(page)
    }

    fn write(&self, dir: &Path) -> Result<()> {
        fs::create_dir_all(dir)?;
        let file = format!("{:x}.json", Sha256::digest(self.url.as_bytes()));
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer(&mut tmp, self)?;
        tmp.persist(dir.join(file))?;
        Ok(())
    }
}

fn folder() -> Result<PathBuf> {
    Ok(crate::library::settings_file()?
        .with_file_name("wiki")
        .join("reading"))
}

pub fn save(json: &str) -> Result<()> {
    Article::parse(json.as_bytes())?.write(&folder()?)
}

pub fn load() -> Result<Vec<(Article, &'static str)>> {
    let mut pages = vec![];
    let dir = folder()?;
    if dir.try_exists()? {
        for entry in fs::read_dir(dir)?.flatten() {
            if entry.path().extension().is_some_and(|ext| ext == "json")
                && let Ok(bytes) = fs::read(entry.path())
                && let Ok(page) = Article::parse(&bytes)
            {
                pages.push((page, "已保存"));
            }
        }
        pages.sort_by(|a, b| a.0.title.cmp(&b.0.title));
    }
    let catalog = Catalog::load();
    for (topic, page) in TOPICS.iter().zip(catalog.pages) {
        if (internal(&page.source) || page.source == "浏览器导入") && !page.lines.is_empty() {
            pages.push((
                Article {
                    title: topic.title.into(),
                    url: topic.chinese(),
                    text: page.lines.join("\n"),
                },
                "助手缓存",
            ));
        }
    }
    for guide in catalog.extra {
        if internal(&guide.url)
            && let Some(title) = guide.page.lines.first()
        {
            pages.push((
                Article {
                    title: title.chars().take(45).collect(),
                    url: guide.url,
                    text: guide.page.lines.join("\n"),
                },
                "订阅缓存",
            ));
        }
    }
    Ok(pages)
}

#[cfg(test)]
mod tests;
