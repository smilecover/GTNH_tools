use super::*;
use std::io::Write;
use zip::{ZipWriter, write::SimpleFileOptions};

#[test]
#[ignore = "设置 GTNH_TEST_CLIENT_ZIP 后，在临时实例中验证完整客户端整合包"]
fn full_client_update() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut req = fixture(root.path(), Mode::Local);
    req.package = std::env::var_os("GTNH_TEST_CLIENT_ZIP")
        .expect("请指定测试 ZIP")
        .into();
    req.from = "2.9.2".into();
    req.to = version::guess(&req.package);
    let plan = inspect(req.clone(), &|_| {})?;
    let result = plan.run(&|_| {})?;
    assert!(layout::prism(&result.game)?.join("instance.cfg").is_file());
    assert!(result.backup.join("old/mods/old.jar").is_file());
    for game in [&result.game, &req.old] {
        assert_eq!(fs::read(game.join("saves/基地/level.dat"))?, b"world");
    }
    assert!(!result.game.join("mods/old.jar").exists());
    Ok(())
}

fn archive(path: &Path, files: &[&str]) -> Result<()> {
    let mut zip = ZipWriter::new(fs::File::create(path)?);
    for name in files {
        zip.start_file(*name, SimpleFileOptions::default())?;
        zip.write_all(b"new")?;
    }
    zip.finish()?;
    Ok(())
}

#[test]
fn creates_prism_sibling_from_zip() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut req = fixture(root.path(), Mode::Local);
    req.package = root.path().join("GT_New_Horizons_2.9.2_Java_17-26.zip");
    archive(
        &req.package,
        &[
            "pack/.minecraft/mods/new.jar",
            "pack/.minecraft/config/pack.cfg",
            "pack/.minecraft/config/txloader/load/extrautils/lang/ru_Ru.lang",
            "pack/.minecraft/config/txloader/load/extrautils/lang/ru_RU.lang",
            "pack/mmc-pack.json",
            "pack/libraries/mod.jar",
            "pack/patches/file.json",
        ],
    )?;
    let result = inspect(req.clone(), &|_| {})?.run(&|_| {})?;
    let launcher = result.game.parent().unwrap();
    assert!(launcher.join("patches/file.json").exists());
    assert!(launcher.join("libraries/mod.jar").exists());
    let lang = result.game.join("config/txloader/load/extrautils/lang");
    for name in ["ru_Ru.lang", "ru_RU.lang"] {
        assert_eq!(fs::read(lang.join(name))?, b"new");
    }
    assert!(fs::read_to_string(launcher.join("instance.cfg"))?.contains("name=GTNH-2.9.2"));
    assert!(result.game.join("saves/基地/level.dat").is_file());
    assert!(req.old.join("mods/old.jar").is_file());
    assert!(!result.can_undo);
    Ok(())
}

#[test]
fn non_prism_instance_exports_a_private_zip_without_picking_a_folder() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut req = fixture(root.path(), Mode::Local);
    let isolated = root.path().join("versions/GTNH 2.8.4");
    fs::create_dir_all(isolated.parent().unwrap())?;
    fs::rename(&req.old, &isolated)?;
    req.old = isolated;
    req.package = root.path().join("GT_New_Horizons_2.9.2_Java_8.zip");
    archive(
        &req.package,
        &[
            "pack/.minecraft/mods/new.jar",
            "pack/.minecraft/config/new.cfg",
            "pack/mmc-pack.json",
        ],
    )?;
    let plan = inspect(req.clone(), &|_| {})?;
    assert!(plan.exporting());
    let result = plan.run(&|_| {})?;
    assert!(result.game.is_file());
    let extracted = super::archive::unpack(&result.game, root.path(), &|_| {})?;
    let game = super::archive::game(extracted.path())?;
    assert!(layout::prism(&game).is_ok());
    assert!(game.join("mods/new.jar").is_file());
    assert!(game.join("saves/基地/level.dat").is_file());
    assert!(req.old.join("mods/old.jar").is_file());
    assert!(result.backup.join("old/saves/基地/level.dat").is_file());
    Ok(())
}

#[test]
fn downloaded_archives_must_match_the_selected_side() -> Result<()> {
    let root = tempfile::tempdir()?;
    let server = root.path().join("server.zip");
    let client = root.path().join("client.zip");
    archive(&server, &["mods/test.jar", "startserver-java9.sh"])?;
    archive(
        &client,
        &[
            "GT New Horizons/.minecraft/mods/test.jar",
            "GT New Horizons/mmc-pack.json",
        ],
    )?;
    super::archive::verify(&server, true)?;
    super::archive::verify(&client, false)?;
    assert!(super::archive::verify(&client, true).is_err());
    assert!(super::archive::verify(&server, false).is_err());
    Ok(())
}

#[test]
fn rejects_unsafe_zip() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut req = fixture(root.path(), Mode::Local);
    req.package = root.path().join("bad.zip");
    archive(&req.package, &["../outside"])?;
    assert!(inspect(req, &|_| {}).is_err());
    assert!(!root.path().join("outside").exists());
    Ok(())
}

#[test]
fn clone_replaces_pack_and_excludes_stale_scripts() -> Result<()> {
    let root = tempfile::tempdir()?;
    let mut req = fixture(root.path(), Mode::Local);
    req.clone_old = true;
    put(&req.old, "custom/data", "keep");
    put(&req.old, "scripts/stale.zs", "remove");
    put(&req.package, "resources/data", "new");
    let outcome = inspect(req.clone(), &|_| {})?.run(&|_| {})?;
    assert_ne!(outcome.game, req.package);
    assert!(outcome.game.join("custom/data").exists());
    assert!(outcome.game.join("resources/data").exists());
    assert!(!outcome.game.join("scripts").exists());
    assert!(!outcome.game.join("mods/old.jar").exists());
    assert!(outcome.game.join("mods/new.jar").exists());
    assert!(req.old.join("scripts/stale.zs").is_file());
    Ok(())
}
