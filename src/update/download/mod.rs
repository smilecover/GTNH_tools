//! 只接受中文维基所列站点对应目录中的正式版整包。
mod http;
mod parallel;
mod progress;
#[cfg(test)]
mod tests;
mod transfer;

use super::version;
use crate::wiki::web;
use anyhow::{Result, ensure};
use scraper::{Html, Selector};
pub use transfer::download;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Source {
    #[default]
    Official,
    Mirror,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Self::Official => "GTNH 官方",
            Self::Mirror => "国内镜像 Gaytnh",
        }
    }

    fn directory(self, server: bool) -> String {
        let host = match self {
            Self::Official => "downloads.gtnewhorizons.com",
            Self::Mirror => "downloads.gaytnh.com",
        };
        let path = if server {
            "ServerPacks"
        } else {
            "Multi_mc_downloads"
        };
        format!("https://{host}/{path}/")
    }

    pub fn list(self, server: bool) -> Result<Vec<Pack>> {
        let index = match self {
            Self::Official => "https://www.gtnewhorizons.com/version-history/".to_owned(),
            Self::Mirror => self.directory(server),
        };
        let bytes = web::fetch(&index, 6_000_000)?;
        let packs = self.parse(server, std::str::from_utf8(&bytes)?);
        ensure!(
            !packs.is_empty(),
            "未找到正式版整合包，请切换下载站或使用本地 ZIP"
        );
        Ok(packs)
    }

    pub(crate) fn parse(self, server: bool, html: &str) -> Vec<Pack> {
        let directory = self.directory(server);
        let links = Selector::parse("a[href]").unwrap();
        let mut packs = Vec::new();
        for node in Html::parse_document(html).select(&links) {
            let href = node.value().attr("href").unwrap();
            let file = href.strip_prefix(&directory).unwrap_or(href);
            if self == Self::Official && file == href {
                continue;
            }
            if let Some(pack) = Pack::parse(file, server, self) {
                packs.push(pack);
            }
        }
        packs.sort_by_cached_key(|pack| {
            std::cmp::Reverse((version::parse(&pack.version).ok(), pack.java != "8"))
        });
        packs.dedup();
        packs
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
    pub version: String,
    pub java: String,
    pub source: Source,
    server: bool,
    file: String,
}

impl Pack {
    fn parse(file: &str, server: bool, source: Source) -> Option<Self> {
        let middle = if server { "_Server_Java_" } else { "_Java_" };
        let (release, java) = file
            .strip_prefix("GT_New_Horizons_")?
            .strip_suffix(".zip")?
            .split_once(middle)?;
        if !release.bytes().all(|c| c.is_ascii_digit() || c == b'.')
            || release.split('.').count() != 3
        {
            return None;
        }
        version::parse(release).ok()?;
        if java != "8" {
            let (start, end) = java.split_once('-')?;
            if start != "17"
                || !end.bytes().all(|b| b.is_ascii_digit())
                || end.parse::<u16>().ok()? < 17
            {
                return None;
            }
        }
        Some(Self {
            version: release.into(),
            java: java.into(),
            file: file.into(),
            server,
            source,
        })
    }

    fn url(&self) -> String {
        format!("{}{}", self.source.directory(self.server), self.file)
    }

    pub fn label(&self) -> String {
        format!("GTNH {}   ·   Java {}", self.version, self.java)
    }
}

pub fn recommended(packs: &[Pack], from: &str) -> Option<usize> {
    packs
        .iter()
        .position(|p| version::check(from, &p.version).is_ok())
}
