mod packages;
mod safety;

use super::*;
use anyhow::Result;
use std::{fs, path::Path};

fn put(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn fixture(root: &Path, mode: Mode) -> Request {
    let old = root.join("GTNH 2.8.4/.minecraft");
    let package = root.join("GTNH 2.9.2/.minecraft");
    for (game, version) in [(&old, "old"), (&package, "new")] {
        put(game, "config/pack.cfg", version);
        put(game, &format!("mods/{version}.jar"), version);
        put(game, "options.txt", version);
        put(game.parent().unwrap(), "mmc-pack.json", version);
    }
    put(&old, "saves/基地/level.dat", "world");
    put(&old, "saves/NEI/global/favorites", "items");
    put(&old, "config/vendingmachine/favourites", "saved");
    put(&old, "journeymap/map", "map");
    Request {
        old,
        package,
        mode,
        clone_old: false,
        selected: choices(mode)
            .into_iter()
            .filter(|item| item.default)
            .map(|item| item.path.into())
            .collect(),
        from: "2.8.4".into(),
        to: "2.9.2".into(),
    }
}

#[test]
fn migration_preserves_data_and_can_undo() -> Result<()> {
    let root = tempfile::tempdir()?;
    let req = fixture(root.path(), Mode::Local);
    let plan = inspect(req.clone(), &|_| {})?;
    assert!(plan.conflicts.contains(&"options.txt".to_string()));
    let mut outcome = plan.run(&|_| {})?;
    let game = &outcome.game;
    assert_eq!(fs::read_to_string(game.join("config/pack.cfg"))?, "new");
    assert_eq!(
        fs::read_to_string(game.join("config/vendingmachine/favourites"))?,
        "saved"
    );
    assert_eq!(
        fs::read_to_string(game.join("saves/基地/level.dat"))?,
        "world"
    );
    assert_eq!(fs::read_to_string(game.join("options.txt"))?, "old");
    assert!(!game.join("mods/old.jar").exists());
    assert!(outcome.backup.join("old/mods/old.jar").is_file());
    assert!(req.old.join("saves/基地/level.dat").is_file());
    outcome.undo()?;
    assert_eq!(fs::read_to_string(outcome.game.join("options.txt"))?, "new");
    assert!(outcome.backup.join("after/saves/基地/level.dat").is_file());
    assert!(outcome.undo().is_err());
    Ok(())
}

#[test]
fn online_migrates_nei_without_local_worlds() -> Result<()> {
    let root = tempfile::tempdir()?;
    let req = fixture(root.path(), Mode::Online);
    put(&req.package, "saves/测试/level.dat", "target");
    let result = inspect(req, &|_| {})?.run(&|_| {})?;
    assert!(result.game.join("saves/NEI/global/favorites").exists());
    assert!(result.game.join("journeymap/map").exists());
    assert!(!result.game.join("saves/基地").exists());
    assert!(result.game.join("saves/测试/level.dat").exists());
    Ok(())
}

#[test]
fn custom_server_world_and_player_data() -> Result<()> {
    let root = tempfile::tempdir()?;
    let req = fixture(root.path(), Mode::Server);
    put(&req.old, "server.properties", "level-name=Factory");
    put(&req.old, "Factory/level.dat", "world");
    put(&req.old, "ops.json", "[]");
    put(&req.old, "config/JourneyMapServer/uuid", "same");
    put(&req.package, "startserver.bat", "new");
    let result = inspect(req, &|_| {})?.run(&|_| {})?;
    for file in [
        "Factory/level.dat",
        "ops.json",
        "config/JourneyMapServer/uuid",
        "startserver.bat",
    ] {
        assert!(result.game.join(file).exists());
    }
    Ok(())
}
