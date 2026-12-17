use super::http::{Client, Object, Site};
use super::*;
use std::{
    io::{Cursor, Read, Write},
    sync::atomic::AtomicBool,
};

#[test]
fn stable_packages_are_sorted_and_source_bound() {
    let html = r#"
    <a href="GT_New_Horizons_2.9.2_Java_8.zip"></a>
    <a href="GT_New_Horizons_2.10.1_Java_17-26.zip"></a>
    <a href="GT_New_Horizons_2.9.2_Java_17-26.zip"></a>
    <a href="GT_New_Horizons_2.9.3-beta_Java_8.zip"></a>
    <a href="GT_New_Horizons_2.9.2_Server_Java_8.zip"></a>
    <a href="https://example.org/GT_New_Horizons_2.9.3_Java_8.zip"></a>
    <a href="../GT_New_Horizons_2.9.4_Java_8.zip"></a>"#;
    let list = Source::Mirror.parse(false, html);
    assert_eq!(list.len(), 3);
    assert_eq!(list[0].version, "2.10.1");
    assert_eq!(recommended(&list, "2.8.4"), Some(1));
    assert_eq!(list[1].java, "17-26");
    assert_eq!(Source::Mirror.parse(true, html).len(), 1);
    assert!(Source::Official.parse(false, html).is_empty());
}

#[test]
fn partial_and_cancelled_downloads_are_discarded() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let pack = Pack::parse("GT_New_Horizons_2.9.2_Java_8.zip", false, Source::Official).unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for file in ["mmc-pack.json", ".minecraft/mods/new.jar"] {
        zip.start_file(file, zip::write::SimpleFileOptions::default())?;
        zip.write_all(b"demo")?;
    }
    let bytes = zip.finish()?.into_inner();
    let size = bytes.len() as u64;
    let receive = |total, stop| {
        transfer::receive(
            &pack,
            dir.path(),
            bytes.as_slice(),
            total,
            &AtomicBool::new(stop),
            &|_| {},
        )
    };
    assert!(receive(size, true).is_err());
    assert!(receive(size + 1, false).is_err());
    assert!(receive(size - 1, false).is_err());
    assert_eq!(std::fs::read_dir(dir.path())?.count(), 0);
    assert!(receive(size, false)?.is_file());
    assert!(receive(size, false).is_err());
    Ok(())
}

#[test]
#[ignore = "需要联网，仅读取目录和 ZIP 头尾分片"]
fn live_sites() -> Result<()> {
    for source in [Source::Mirror, Source::Official] {
        for server in [false, true] {
            let packs = source.list(server)?;
            let pack = &packs[0];
            println!("{} 个包，检查 {}", packs.len(), pack.url());
            let mut magic = [0; 4];
            let site = Client::new(pack);
            let probe = site.get(Some(0..1), None)?;
            println!(
                "探测 HTTP {}，范围 {:?}，标识 {:?}",
                probe.status(),
                probe.header("Content-Range"),
                probe.header("ETag")
            );
            let object =
                Object::probe(&probe).ok_or_else(|| anyhow::anyhow!("此站未返回分片信息"))?;
            let (head, tail) = std::thread::scope(|scope| {
                let head = scope.spawn(|| object.part(&site, 0..4));
                let tail = object.part(&site, object.total - 32..object.total);
                (head.join().unwrap(), tail)
            });
            head?
                .expect("文件头分片错误")
                .into_reader()
                .read_exact(&mut magic)?;
            assert_eq!(magic, *b"PK\x03\x04");
            let mut end = [0; 32];
            tail?
                .expect("文件尾分片错误")
                .into_reader()
                .read_exact(&mut end)?;
            assert!(end.windows(4).any(|w| w == b"PK\x05\x06"));
        }
    }
    Ok(())
}
