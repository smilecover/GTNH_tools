pub mod follow;
mod parse;
mod picks;
pub mod reading;
mod sync;
pub mod web;

use serde::{Deserialize, Serialize};
use std::time::SystemTime;
pub use sync::{Catalog, import, refresh};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Kind {
    Mod,
    Pack,
}

impl Kind {
    pub fn folder(self) -> &'static str {
        match self {
            Self::Mod => "mods",
            Self::Pack => "resourcepacks",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Mod => "jar",
            Self::Pack => "zip",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub details: String,
    pub link: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Page {
    pub source: String,
    pub updated: u64,
    pub items: Vec<Item>,
    pub lines: Vec<String>,
}

pub struct Topic {
    pub title: &'static str,
    pub en: &'static str,
}

pub const SERVER_UTILITIES: usize = 6;
pub const TOPICS: &[Topic] = &[
    Topic {
        title: "可添加MOD",
        en: "Additional_Mods",
    },
    Topic {
        title: "资源包与光影",
        en: "Resource_Packs",
    },
    Topic {
        title: "命令与配置",
        en: "Pollution",
    },
    Topic {
        title: "指南:安装及更新游戏",
        en: "Installing_and_Migrating",
    },
    Topic {
        title: "指南:服务器搭建",
        en: "Server_Setup",
    },
    Topic {
        title: "首页",
        en: "Main_Page",
    },
    Topic {
        title: "ServerUtilities",
        en: "ServerUtilities",
    },
];

impl Topic {
    pub fn chinese(&self) -> String {
        format!("https://gtnh.huijiwiki.com/wiki/{}", self.title)
    }
    pub fn english(&self) -> String {
        format!("https://wiki.gtnewhorizons.com/wiki/{}", self.en)
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests;
