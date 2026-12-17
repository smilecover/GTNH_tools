use super::{Catalog, Item, Kind};

/// 首次离线时提供中文入口。在线目录按项目链接去重，保留站点给出的兼容提示。
const MODS: &[(&str, &str, &str)] = &[
    (
        "DarkTextFix",
        "深色界面文字修复。客户端安装。",
        "eudesjuniorr/DarkTextFix",
    ),
    (
        "WorldEdit GTNH",
        "建筑编辑工具。联机先咨询服主。",
        "GTNewHorizons/worldedit-gtnh",
    ),
    (
        "NotEnoughCharacters",
        "NEI 拼音搜索。汉化包可能已经附带，请勿重复安装。",
        "GTNewHorizons/NotEnoughCharacters",
    ),
    (
        "Sound Physics",
        "环境音效和空间回声。检查是否已有同类模组。",
        "mist475/Sound-Physics",
    ),
    (
        "GTNH Controller Support",
        "使用手柄操作。",
        "GOjayson/GTNH-Controller-Support",
    ),
    ("InfoHUD", "在游戏界面上显示信息。", "evgengoldwar/InfoHUD"),
];
const PACKS: &[(&str, &str, &str)] = &[
    (
        "Modernity-GTNH",
        "现代风格材质。主包选择 Modernity 版本 ZIP，深色界面另选 Dark-UI 并放在主包上方。",
        "ModernityGTNH/Modernity-GTNH",
    ),
    (
        "GTNH Faithful Textures",
        "32×32 像素风格材质。",
        "Ethryan/GTNH-Faithful-Textures",
    ),
    (
        "Dark GTNH Reimagined",
        "面向 2.9 系列的深色界面，请核对文件名中的版本。",
        "Kuliiuu/Dark-GTNH-Reimagined",
    ),
    (
        "Shadow UI",
        "深色界面，按原版或 Modernity 选择文件。",
        "Ranzuu/Shadow-UI",
    ),
    ("AE2 Dark Mode", "深色 AE2 纹理。", "Ranzuu/AE2-Dark-Mode"),
];

impl Catalog {
    pub fn entries(&self, kind: Kind) -> Vec<Item> {
        let (index, base) = match kind {
            Kind::Mod => (0, MODS),
            Kind::Pack => (1, PACKS),
        };
        let mut live = self.pages[index].items.clone();
        let mut items = vec![];
        for &(name, blurb, repo) in base {
            let link = format!("https://github.com/{repo}");
            let found = live.iter().position(|item| {
                item.link.eq_ignore_ascii_case(&link)
                    || item
                        .link
                        .to_lowercase()
                        .starts_with(&format!("{}/", link.to_lowercase()))
            });
            let details = match found {
                Some(i) => format!("{blurb}  {}", live.remove(i).details),
                None => format!("{blurb}  · 内置参考，当前同步页未匹配"),
            };
            items.push(Item {
                name: name.into(),
                details,
                link,
            });
        }
        items.extend(live);
        items
    }
}
