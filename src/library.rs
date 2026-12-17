use crate::instance;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub struct Library {
    file: PathBuf,
    roots: Vec<PathBuf>,
}

impl Library {
    pub fn load(file: PathBuf) -> io::Result<Self> {
        let roots = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e),
        };
        Ok(Self { file, roots })
    }

    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    pub fn add(&mut self, folder: &Path) -> io::Result<usize> {
        let root = instance::locate(folder)?;
        let canonical = root.canonicalize()?;
        let existing = self.roots.iter().position(|other| {
            other == &root || other.canonicalize().is_ok_and(|path| path == canonical)
        });
        if let Some(index) = existing {
            return Ok(index);
        }

        let mut next = self.roots.clone();
        next.push(root);
        self.save(next)?;
        Ok(self.roots.len() - 1)
    }

    /// 只修改登记列表，不对游戏目录执行任何写操作。
    pub fn forget(&mut self, index: usize) -> io::Result<()> {
        let mut next = self.roots.clone();
        next.remove(index);
        self.save(next)
    }

    // 先写临时文件，保存成功后再替换内存中的列表。
    fn save(&mut self, next: Vec<PathBuf>) -> io::Result<()> {
        if let Some(dir) = self.file.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = self
            .file
            .with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, serde_json::to_vec_pretty(&next)?)?;
        fs::rename(temp, &self.file)?;
        self.roots = next;
        Ok(())
    }
}

pub fn settings_file() -> io::Result<PathBuf> {
    Ok(data_directory()?.join("GTNH Tools").join("instances.json"))
}

#[cfg(windows)]
fn data_directory() -> io::Result<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("找不到用户数据目录"))
}

#[cfg(not(windows))]
fn data_directory() -> io::Result<PathBuf> {
    let home = std::env::home_dir().ok_or_else(|| io::Error::other("找不到用户主目录"))?;
    // 已有用户继续使用原目录，避免实例和安装记录分散到两个位置。
    if home.join("GTNH Tools").try_exists()? {
        return Ok(home);
    }
    if cfg!(target_os = "macos") {
        return Ok(home.join("Library/Application Support"));
    }
    Ok(std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".local/share")))
}
