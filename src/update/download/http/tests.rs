//! 本地 HTTP 服务验证多线程文件写入和重试，全程不访问外网。
mod server;

use super::*;
use crate::update::download::{
    Source,
    parallel::{CHUNK, WORKERS},
    transfer,
};
use server::{Behavior, Server};
use std::{
    fs,
    io::{Cursor, Write},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

fn archive(chunks: u64) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("mmc-pack.json", opts)?;
    zip.write_all(b"{}")?;
    zip.start_file(".minecraft/mods/test.jar", opts)?;
    for i in 0..=CHUNK * chunks / 65536 {
        zip.write_all(&vec![i as u8; 65536])?;
    }
    Ok(zip.finish()?.into_inner())
}

fn exercise(behavior: Behavior) -> Result<Vec<String>> {
    let bytes = archive(if behavior == Behavior::Parallel {
        WORKERS as u64
    } else {
        2
    })?;
    let dir = tempfile::tempdir()?;
    let pack = Pack::parse("GT_New_Horizons_2.9.3_Java_8.zip", false, Source::Official).unwrap();
    let mut client = Client::new(&pack);
    let cancel = AtomicBool::new(false);
    let requests = Mutex::new(Vec::new());
    let server = Server {
        bytes: &bytes,
        behavior,
        cancel: &cancel,
        requests: &requests,
    };
    let result = server.run(|url| {
        client.url = url;
        transfer::fetch(&pack, dir.path(), &client, &cancel, &|_| {})
    });
    if behavior == Behavior::Cancel {
        assert!(cancel.load(Ordering::Relaxed));
        assert!(result.unwrap_err().to_string().contains("取消"));
        assert_eq!(fs::read_dir(dir.path())?.count(), 0);
    } else {
        let saved = fs::read(result?)?;
        assert!(saved == bytes, "下载文件与原 ZIP 不一致");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
    }
    Ok(requests.into_inner().unwrap())
}

#[test]
fn six_workers_can_fetch_concurrently_and_claim_remaining_work() -> Result<()> {
    let requests = exercise(Behavior::Parallel)?;
    assert_eq!(requests.len(), WORKERS + 2);
    assert!(!requests.iter().any(|r| r == "full"));
    Ok(())
}

#[test]
fn missing_suffix_is_retried_without_repeating_completed_ranges() -> Result<()> {
    let requests = exercise(Behavior::Truncate)?;
    assert!(
        requests.contains(&format!("bytes=65536-{}", CHUNK - 1)),
        "{requests:?}"
    );
    assert_eq!(requests.len(), 5);
    Ok(())
}

#[test]
fn changed_etag_discards_all_parts_before_single_connection() -> Result<()> {
    let requests = exercise(Behavior::Changed)?;
    assert_eq!(requests.last().unwrap(), "full");
    Ok(())
}

#[test]
fn ignored_range_reuses_full_response() -> Result<()> {
    assert_eq!(exercise(Behavior::Ignore)?, ["bytes=0-0"]);
    Ok(())
}

#[test]
fn cancellation_does_not_restart_download() -> Result<()> {
    assert!(!exercise(Behavior::Cancel)?.iter().any(|r| r == "full"));
    Ok(())
}
