use super::{
    Pack,
    http::{self, Client, Object, Site},
    parallel::{CHUNK, Pool},
    progress::Meter,
};
use crate::library;
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use tempfile::NamedTempFile;

const LIMIT: u64 = 3 * 1024 * 1024 * 1024;

pub(super) fn active(cancel: &AtomicBool) -> Result<()> {
    ensure!(
        !cancel.load(Ordering::Relaxed),
        "下载已取消，旧实例未改动。"
    );
    Ok(())
}

pub fn download(
    pack: &Pack,
    old: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(&str),
) -> Result<PathBuf> {
    let dir = library::settings_file()?.with_file_name("downloads");
    fs::create_dir_all(&dir)?;
    crate::update::files::independent(old, &dir)?;
    let tmp = tempfile::Builder::new().prefix("GTNH-").tempdir_in(dir)?;
    let path = fetch(pack, tmp.path(), &Client::new(pack), cancel, progress)?;
    let _ = tmp.keep();
    Ok(path)
}

pub(super) fn fetch(
    pack: &Pack,
    dir: &Path,
    site: &dyn Site,
    cancel: &AtomicBool,
    progress: &dyn Fn(&str),
) -> Result<PathBuf> {
    active(cancel)?;
    progress(&format!("正在检测{}的分片支持…", pack.source.label()));
    if let Ok(response) = site.get(Some(0..1), None) {
        active(cancel)?;
        if response.status() == 200 {
            // 忽略 Range 的服务器已开始发送完整文件，复用同一连接。
            return single(pack, dir, response, cancel, progress);
        }
        if let Some(object) = Object::probe(&response)
            && object.total > CHUNK
        {
            drop(response);
            let tmp = prepare(dir, object.total)?;
            let pool = Pool {
                site,
                object: &object,
                cancel,
                chunk: CHUNK,
            };
            let mut meter = Meter::new(pack.source, pool.workers(), object.total, progress);
            if pool.run(&tmp, &mut meter)? {
                return finish(tmp, dir, pack, cancel, progress);
            }
        }
    }
    active(cancel)?;
    progress("分片不可用，正在切换为单连接下载…");
    let response = site.get(None, None)?;
    single(pack, dir, response, cancel, progress)
}

fn single(
    pack: &Pack,
    dir: &Path,
    response: ureq::Response,
    cancel: &AtomicBool,
    progress: &dyn Fn(&str),
) -> Result<PathBuf> {
    ensure!(
        response.status() == 200 && response.header("Content-Range").is_none(),
        "下载站未返回完整文件，请换站重试"
    );
    let total = http::length(&response).context("下载站没有提供文件大小，请切换下载站")?;
    receive(pack, dir, response.into_reader(), total, cancel, progress)
}

fn prepare(dir: &Path, total: u64) -> Result<NamedTempFile> {
    ensure!(
        (4..=LIMIT).contains(&total),
        "整合包大小异常，下载上限为 3 GiB"
    );
    ensure!(
        fs4::available_space(dir)? > total + 64 * 1024 * 1024,
        "工具数据目录空间不足，请留出至少 {} MB",
        total / 1_000_000 + 68
    );
    Ok(NamedTempFile::new_in(dir)?)
}

pub(super) fn receive(
    pack: &Pack,
    dir: &Path,
    mut input: impl Read,
    total: u64,
    cancel: &AtomicBool,
    progress: &dyn Fn(&str),
) -> Result<PathBuf> {
    let mut tmp = prepare(dir, total)?;
    let mut buffer = vec![0u8; 256 * 1024];
    let mut count = 0;
    let mut meter = Meter::new(pack.source, 1, total, progress);
    loop {
        active(cancel)?;
        let n = input
            .read(&mut buffer)
            .context("下载中断，请重试或切换下载站")?;
        if n == 0 {
            break;
        }
        count += n as u64;
        ensure!(count <= total, "下载长度异常");
        tmp.write_all(&buffer[..n])?;
        meter.update(count);
    }
    ensure!(count == total, "文件不完整，请重试或切换下载站");
    tmp.flush()?;
    finish(tmp, dir, pack, cancel, progress)
}

fn finish(
    tmp: NamedTempFile,
    dir: &Path,
    pack: &Pack,
    cancel: &AtomicBool,
    progress: &dyn Fn(&str),
) -> Result<PathBuf> {
    active(cancel)?;
    progress("正在检查 ZIP 目录和整合包类型");
    crate::update::archive::verify(tmp.path(), pack.server)?;
    active(cancel)?;
    let path = dir.join(&pack.file);
    tmp.persist_noclobber(&path)?;
    Ok(path)
}
