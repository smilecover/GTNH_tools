use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// 接受游戏目录，也接受包含游戏目录的启动器实例文件夹。
pub fn locate(folder: &Path) -> io::Result<PathBuf> {
    let candidates = [
        folder.to_owned(),
        folder.join(".minecraft"),
        folder.join("minecraft"),
    ];
    candidates
        .into_iter()
        .find(|dir| {
            ["mods", "config", "saves"]
                .iter()
                .any(|name| dir.join(name).is_dir())
        })
        .ok_or_else(|| {
            io::Error::other("未找到游戏目录。请选择包含 mods、config 或 saves 的文件夹。")
        })
}

pub fn name(root: &Path) -> String {
    let folder = match root.file_name().and_then(|n| n.to_str()) {
        Some(".minecraft" | "minecraft") => root.parent().unwrap_or(root),
        _ => root,
    };
    folder
        .file_name()
        .unwrap_or(folder.as_os_str())
        .to_string_lossy()
        .into_owned()
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Section {
    #[default]
    Saves,
    Config,
    Mods,
}

impl Section {
    pub const ALL: [Self; 3] = [Self::Saves, Self::Config, Self::Mods];

    pub fn folder(self) -> &'static str {
        match self {
            Self::Saves => "saves",
            Self::Config => "config",
            Self::Mods => "mods",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Saves => "世界存档",
            Self::Config => "配置文件",
            Self::Mods => "模组目录",
        }
    }

    pub fn entries(self, root: &Path) -> io::Result<Vec<PathBuf>> {
        if !root.is_dir() {
            return Err(io::Error::other("无法访问实例，请检查路径或磁盘连接。"));
        }
        let dir = root.join(self.folder());
        if !dir.try_exists()? {
            return Ok(Vec::new());
        }

        let mut items = Vec::new();
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if self != Self::Saves || path.join("level.dat").is_file() {
                items.push(path);
            }
        }
        items.sort_by_cached_key(|p| p.as_os_str().to_string_lossy().to_lowercase());
        Ok(items)
    }
}
