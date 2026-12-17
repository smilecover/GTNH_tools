use super::*;
use std::io::Cursor;
use zip::{ZipWriter, write::SimpleFileOptions};

#[test]
fn local_install_is_client_only_and_preserves_names() -> Result<()> {
    let root = tempfile::tempdir()?;
    let file = root.path().join("Local-1.jar");
    fs::write(&file, sample()?)?;
    local(root.path(), Kind::Mod, &file)?;
    assert!(root.path().join("mods/Local-1.jar").is_file());
    let server = tempfile::tempdir()?;
    fs::write(server.path().join("server.properties"), "")?;
    assert!(local(server.path(), Kind::Mod, &file).is_err());
    Ok(())
}

fn sample() -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    zip.start_file("demo.class", SimpleFileOptions::default())?;
    zip.write_all(b"test")?;
    Ok(zip.finish()?.into_inner())
}

fn asset(name: &str) -> Asset {
    Asset {
        kind: Kind::Mod,
        name: "Example".into(),
        project: "https://github.com/demo/mod".into(),
        version: "1".into(),
        filename: name.into(),
        download: String::new(),
        digest: String::new(),
    }
}

#[test]
fn managed_install_and_rollback() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    let mut db = vec![];
    files::apply(
        root,
        asset("Mod-1.jar"),
        sample()?,
        false,
        vec![],
        |records| {
            db = records.to_vec();
            Ok(())
        },
    )?;
    assert!(
        files::apply(
            root,
            asset("Mod-2.jar"),
            sample()?,
            false,
            db.clone(),
            |_| anyhow::bail!("no disk space")
        )
        .is_err()
    );
    assert!(root.join("mods/Mod-1.jar").is_file());
    assert!(!root.join("mods/Mod-2.jar").exists());
    files::apply(root, asset("Mod-2.jar"), sample()?, false, db, |_| Ok(()))?;
    assert!(!root.join("mods/Mod-1.jar").exists());
    assert!(root.join("mods/Mod-2.jar").exists());
    Ok(())
}

#[test]
fn rejects_unmanaged_and_unsafe_files() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    fs::create_dir(root.join("mods"))?;
    fs::write(root.join("mods/Mod-1.jar"), "local")?;
    for name in ["Mod-2.jar", "../outside.jar", "x:evil.jar", "bad.exe"] {
        assert!(files::apply(root, asset(name), sample()?, false, vec![], |_| Ok(())).is_err());
    }
    assert_eq!(fs::read_to_string(root.join("mods/Mod-1.jar"))?, "local");
    assert!(
        updates::matching(
            &asset("Mod-1.jar"),
            vec![asset("Mod-2.jar"), asset("Mod-3.jar")]
        )
        .is_err()
    );
    Ok(())
}
