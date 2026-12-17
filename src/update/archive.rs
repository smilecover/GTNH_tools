mod extract;

use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};
use tempfile::TempDir;
use zip::ZipArchive;

pub(super) fn verify(path: &Path, is_server: bool) -> Result<()> {
    let zip =
        zip::ZipArchive::new(fs::File::open(path)?).context("下载内容不是完整 ZIP，请换站重试")?;
    ensure!(zip.len() <= 150_000, "ZIP 条目过多");
    let mut launcher = false;
    let mut server = false;
    let mut mods = false;
    for entry in zip.file_names() {
        let name = entry?;
        launcher |= name.rsplit('/').next() == Some("mmc-pack.json");
        server |= matches!(
            name.rsplit('/').next(),
            Some(
                "server.properties"
                    | "startserver.bat"
                    | "startserver.sh"
                    | "startserver-java9.bat"
                    | "startserver-java9.sh"
            )
        );
        mods |= name.ends_with(".jar") && name.split('/').any(|part| part == "mods");
    }
    ensure!(
        launcher != is_server && (!is_server || server) && mods,
        "下载内容与所选整合包类型不符"
    );
    Ok(())
}

pub fn unpack(file: &Path, parent: &Path, progress: &dyn Fn(&str)) -> Result<TempDir> {
    let mut zip = ZipArchive::new(fs::File::open(file)?)
        .context("请使用从 GTNH 官网下载的完整 ZIP 文件。若下载中断，请重新下载。")?;
    ensure!(
        zip.len() <= 150_000,
        "压缩包条目过多，请检查是否选对官方包。"
    );
    let out = tempfile::Builder::new()
        .prefix(".gtnh-zip-")
        .tempdir_in(parent)?;
    let mut quota = fs4::available_space(parent)?.min(16 * 1024 * 1024 * 1024);
    let count = zip.len();
    for index in 0..count {
        let mut entry = zip.by_index(index)?;
        let relative = entry.enclosed_name().context("压缩包中有越界路径")?;
        ensure!(
            !entry.is_symlink() && safe(&relative),
            "不支持压缩包中的链接或特殊路径 {}",
            relative.display()
        );
        let path = out.path().join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(&path)
                .with_context(|| format!("无法创建 ZIP 目录 {}", relative.display()))?;
            continue;
        }
        let size = entry.size();
        quota = quota
            .checked_sub(size)
            .context("解压空间不足，或压缩包解压后超过 16 GB。")?;
        extract::write_entry(&path, size, &mut entry)
            .with_context(|| format!("解压 ZIP 条目失败，路径为 {}", relative.display()))?;
        if index % 100 == 0 {
            progress(&format!("正在解压新版  {index} / {count}"));
        }
    }
    Ok(out)
}

fn safe(path: &Path) -> bool {
    path.components().all(|part| {
        let Component::Normal(name) = part else {
            return false;
        };
        let name = name.to_string_lossy();
        !name.contains([':', '\\', '\0']) && !name.ends_with(['.', ' '])
    })
}

/// 部分压缩包外面还有一层以版本号命名的目录。
pub fn game(root: &Path) -> Result<PathBuf> {
    if let Ok(path) = crate::instance::locate(root) {
        return Ok(path);
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(root)? {
        let child = entry?.path();
        if let Ok(path) = crate::instance::locate(&child) {
            found.push(path);
        }
    }
    ensure!(
        found.len() == 1,
        "没有找到唯一的游戏目录，请选择完整的 GTNH 官方包或已安装的新实例。"
    );
    Ok(found.remove(0))
}
