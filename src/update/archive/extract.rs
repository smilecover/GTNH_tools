use crate::update::files;
use anyhow::{Context, Result, ensure};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

pub(super) fn write_entry(path: &Path, size: u64, input: impl Read) -> Result<()> {
    fs::create_dir_all(path.parent().context("非法路径")?)?;
    let mut input = input.take(size + 1);
    match File::create_new(path) {
        Ok(mut target) => {
            let written = io::copy(&mut input, &mut target)?;
            ensure!(written == size, "ZIP 文件长度不匹配，请重新下载。");
        }
        // 让目标文件系统判断是否同名，区分大小写的磁盘仍然保留两个文件。
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let meta = files::check(path)?;
            ensure!(meta.is_file(), "ZIP 内的文件和目录重名，已停止解压。");
            ensure!(
                meta.len() == size && identical(File::open(path)?, input, size)?,
                "ZIP 内有同名文件或仅大小写不同的文件，内容不一致，已停止解压。请更换整合包。"
            );
        }
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

/// 对冲突项逐字节比较，读到 ZIP 条目结束以触发完整性检查。
fn identical(mut previous: File, mut input: impl Read, size: u64) -> io::Result<bool> {
    let mut left = [0; 16384];
    let mut right = [0; 16384];
    let mut count = 0;
    loop {
        let n = input.read(&mut right)?;
        if n == 0 {
            return Ok(count == size);
        }
        count += n as u64;
        if count > size {
            return Ok(false);
        }
        previous.read_exact(&mut left[..n])?;
        if left[..n] != right[..n] {
            return Ok(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_must_match_every_byte() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("ru_RU.lang");
        let data = vec![42; 33000];
        let size = data.len() as u64;
        write_entry(&path, size, &data[..])?;
        write_entry(&path, size, &data[..])?;
        let mut changed = data.clone();
        changed[32768] = 0;
        assert!(write_entry(&path, size, &changed[..]).is_err());
        assert!(write_entry(&path, size, &data[1..]).is_err());
        assert!(write_entry(&path, size - 1, &data[1..]).is_err());
        assert!(write_entry(&path, size, data.as_slice().chain(&b"x"[..])).is_err());
        assert_eq!(fs::read(&path)?, data);
        Ok(())
    }

    #[test]
    fn file_cannot_replace_a_directory() -> Result<()> {
        let dir = tempfile::tempdir()?;
        assert!(write_entry(dir.path(), 0, io::empty()).is_err());
        assert!(dir.path().is_dir());
        Ok(())
    }
}
