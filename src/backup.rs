use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// 每次创建独立的备份目录。复制中断时保留 .partial，避免与完整备份混淆。
pub fn create(source: &Path, destination: &Path) -> io::Result<PathBuf> {
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_millis();
    let name = source
        .file_name()
        .ok_or_else(|| io::Error::other("缺少备份目录名"))?;
    if !source.is_dir() || is_link(&fs::symlink_metadata(source)?) {
        return Err(io::Error::other(
            "请选择真实的存档或配置目录，不能使用目录链接。",
        ));
    }
    if destination
        .canonicalize()?
        .starts_with(source.canonicalize()?)
    {
        return Err(io::Error::other("备份位置不能在源目录内，请另选位置。"));
    }

    let folder = destination.join(format!("GTNH-{timestamp}"));
    fs::create_dir(&folder)?;
    let partial = folder.join(".partial");
    copy_directory(source, &partial)
        .map_err(|e| io::Error::other(format!("{e}，未完成的备份位于 {}", partial.display())))?;
    let complete = folder.join(name);
    fs::rename(partial, &complete)?;
    Ok(complete)
}

fn copy_directory(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        let metadata = fs::symlink_metadata(&source)?;
        if is_link(&metadata) {
            return Err(io::Error::other(format!(
                "遇到文件或目录链接 {}",
                source.display()
            )));
        }
        if metadata.is_dir() {
            copy_directory(&source, &target)?;
        } else if metadata.is_file() {
            let mut input = fs::File::open(&source)?;
            let mut output = fs::File::create_new(target)?;
            io::copy(&mut input, &mut output)?;
        } else {
            return Err(io::Error::other(format!(
                "无法复制特殊文件 {}",
                source.display()
            )));
        }
    }
    Ok(())
}

#[cfg(windows)]
pub(crate) fn is_link(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
pub(crate) fn is_link(metadata: &fs::Metadata) -> bool {
    metadata.is_symlink()
}
