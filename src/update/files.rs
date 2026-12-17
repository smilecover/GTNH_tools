use crate::backup::is_link;
use anyhow::{Context, Result, ensure};
use std::{fs, io, path::Path};

pub fn independent(left: &Path, right: &Path) -> Result<()> {
    let a = left.canonicalize()?;
    let b = right.canonicalize()?;
    ensure!(
        !a.starts_with(&b) && !b.starts_with(&a),
        "两个目录相同或互相包含。请在启动器中新建独立实例，开启版本隔离后重试。"
    );
    Ok(())
}

pub fn check(path: &Path) -> Result<fs::Metadata> {
    let meta =
        fs::symlink_metadata(path).with_context(|| format!("无法读取 {}", path.display()))?;
    ensure!(
        !is_link(&meta) && (meta.is_file() || meta.is_dir()),
        "发现链接或特殊文件，请先改用独立的普通目录。位置为 {}",
        path.display()
    );
    Ok(meta)
}

pub fn measure(path: &Path) -> Result<u64> {
    let meta = check(path)?;
    if meta.is_file() {
        return Ok(meta.len());
    }
    let mut total = 0;
    for entry in fs::read_dir(path).with_context(|| format!("无法打开 {}", path.display()))? {
        total += measure(&entry?.path())?;
    }
    Ok(total)
}

/// 过滤的是源根目录下的相对路径。只向新建目录写入，绝不覆盖已存在的文件。
pub fn copy(from: &Path, to: &Path, skip: &[String]) -> Result<()> {
    copy_progress(from, to, skip, &|_| {})
}

pub fn copy_progress(
    from: &Path,
    to: &Path,
    skip: &[String],
    progress: &dyn Fn(&str),
) -> Result<()> {
    let mut count = 0;
    let mut bytes = 0;
    let mut last = std::time::Instant::now();
    let mut report = |len| {
        count += 1;
        bytes += len;
        if last.elapsed().as_millis() >= 300 {
            progress(&format!(
                "正在复制 {}，已写入 {count} 个文件，共 {}",
                from.file_name().unwrap_or_default().to_string_lossy(),
                super::size(bytes)
            ));
            last = std::time::Instant::now();
        }
    };
    visit(from, to, Path::new(""), skip, &mut report).with_context(|| {
        format!(
            "复制 {} 到 {} 失败，请检查空间及文件占用",
            from.display(),
            to.display()
        )
    })
}

fn visit(
    from: &Path,
    to: &Path,
    relative: &Path,
    skip: &[String],
    report: &mut dyn FnMut(u64),
) -> Result<()> {
    let key = relative.to_string_lossy().replace('\\', "/");
    if skip.iter().any(|item| item.eq_ignore_ascii_case(&key)) {
        return Ok(());
    }
    let meta = check(from)?;
    if meta.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let name = entry.file_name();
            visit(
                &entry.path(),
                &to.join(&name),
                &relative.join(&name),
                skip,
                report,
            )?;
        }
    } else {
        fs::create_dir_all(to.parent().context("目标文件缺少上级目录")?)?;
        let mut source = fs::File::open(from)?;
        let mut output =
            fs::File::create_new(to).with_context(|| format!("无法写入 {}", to.display()))?;
        let written = io::copy(&mut source, &mut output)?;
        report(written);
        ensure!(
            written == meta.len() && source.metadata()?.modified()? == meta.modified()?,
            "复制中发现文件有变化，请退出游戏后重试。文件为 {}",
            from.display()
        );
        #[cfg(unix)]
        fs::set_permissions(to, meta.permissions())?;
    }
    Ok(())
}
