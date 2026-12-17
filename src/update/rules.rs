use super::Mode;
use anyhow::{Context, Result, ensure};
use std::{fs, path::Path};

pub struct Item {
    pub path: &'static str,
    pub title: &'static str,
    pub default: bool,
}

pub fn choices(mode: Mode) -> Vec<Item> {
    let mut items = Vec::new();
    let mut add = |path, title, default| {
        items.push(Item {
            path,
            title,
            default,
        })
    };
    if mode == Mode::Server {
        add("config/JourneyMapServer", "地图识别码", true);
        add("visualprospecting", "矿脉记录", true);
        add("server.properties", "服务器设置与世界名称", true);
        add("usercache.json", "玩家身份缓存", true);
        add("usernamecache.json", "玩家名缓存", true);
        add("ops.json", "管理员名单", true);
        add("whitelist.json", "白名单", true);
        add("banned-ips.json", "封禁 IP", true);
        add("banned-players.json", "封禁玩家", true);
        add("eula.txt", "原有许可设置", true);
        add("startserver.bat", "旧版启动脚本（仅确认兼容时选择）", false);
        return items;
    }
    if mode == Mode::Local {
        add("saves", "全部单机世界和 NEI 数据", true);
    } else {
        add("saves/NEI/global", "NEI 全局设置", true);
    }
    add("journeymap", "旅行地图与路标", true);
    add("visualprospecting", "矿脉记录", true);
    add("TCNodeTracker", "神秘节点记录", true);
    add("options.txt", "快捷键、画面与声音", true);
    if mode == Mode::Online {
        return items;
    }
    add("schematics", "建筑投影", true);
    add("shaderpacks", "光影包", true);
    add("config/shaders.properties", "光影设置", true);
    add("screenshots", "截图", true);
    add("localconfig.cfg", "个人配置补丁", true);
    add("BotaniaVars.dat", "植物魔法书签", true);
    add("optionsnf.txt", "附加选项", true);
    add("servers.dat", "服务器列表", true);
    add("config/vendingmachine/favourites", "售货机收藏", true);
    add("ESM", "声音屏蔽设置", true);
    add("backups", "历史备份（可能很大）", false);
    add("resourcepacks", "自装资源包（请确认兼容）", false);
    items
}

pub fn world_name(root: &Path) -> Result<String> {
    let properties = fs::read_to_string(root.join("server.properties"))
        .context("请先启动一次旧服务端，确认 server.properties 存在并使用 UTF-8 编码")?;
    let level = properties
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(key, _)| key.trim() == "level-name")
        .map(|(_, value)| value.trim())
        .next_back()
        .unwrap_or("world");
    ensure!(
        !level.is_empty()
            && !level.contains(['/', '\\', ':'])
            && !level.ends_with(['.', ' '])
            && !level.starts_with('.')
            && !["mods", "config", "libraries", "scripts", "resources"]
                .iter()
                .any(|name| level.eq_ignore_ascii_case(name)),
        "请检查 server.properties 的 level-name，只支持普通的单层世界目录名。"
    );
    ensure!(
        root.join(level).join("level.dat").is_file(),
        "没有找到服务端世界 {level}/level.dat，请检查 level-name。"
    );
    Ok(level.into())
}
