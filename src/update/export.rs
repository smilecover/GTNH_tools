//! 对没有 Prism 实例元数据的启动器生成私有导入包，不直接改写其版本索引。
use super::files;
use anyhow::{Context, Result, ensure};
use std::{fs, io, path::Path};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

pub fn write(root: &Path, target: &Path) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(target.parent().context("找不到导入包目录")?)?;
    let mut zip = ZipWriter::new(tmp.as_file_mut());
    add(&mut zip, root, root)?;
    zip.finish()?.sync_all()?;
    tmp.persist_noclobber(target)?;
    Ok(())
}

fn add(zip: &mut ZipWriter<&mut fs::File>, root: &Path, dir: &Path) -> Result<()> {
    for item in fs::read_dir(dir)? {
        let path = item?.path();
        let meta = files::check(&path)?;
        if meta.is_dir() {
            add(zip, root, &path)?;
            continue;
        }
        let name = path
            .strip_prefix(root)?
            .to_str()
            .context("文件名不是 UTF-8，无法制作导入包")?;
        #[cfg(unix)]
        ensure!(!name.contains('\\'), "文件名含有反斜杠，无法制作导入包");
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .large_file(meta.len() >= u32::MAX as u64);
        zip.start_file(name.replace('\\', "/"), options)?;
        let written = io::copy(&mut fs::File::open(&path)?, zip)?;
        ensure!(written == meta.len(), "导入包写入不完整");
    }
    Ok(())
}
