use crate::{backup, instance, instance::Section, library::Library};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) struct Sandbox(pub PathBuf);

impl Sandbox {
    pub fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("gtnh-test-{}-{id}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn recognizes_game_and_launcher_folders() {
    let dir = Sandbox::new();
    assert!(instance::locate(&dir.0).is_err());
    for name in [".minecraft", "minecraft"] {
        let launcher = dir.0.join(format!("实例-{name}"));
        let game = launcher.join(name);
        fs::create_dir_all(game.join("mods")).unwrap();
        assert_eq!(instance::locate(&launcher).unwrap(), game);
        assert_eq!(instance::locate(&game).unwrap(), game);
        assert_eq!(instance::name(&game), format!("实例-{name}"));
    }
}

#[test]
fn library_persists_deduplicates_and_forgets_without_deleting() {
    let dir = Sandbox::new();
    let game = dir.0.join(".minecraft");
    let config = game.join("config/example.cfg");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "示例").unwrap();
    let file = dir.0.join("app/instances.json");
    let mut library = Library::load(file.clone()).unwrap();
    library.add(&dir.0).unwrap();
    library.add(&game).unwrap();
    let mut loaded = Library::load(file.clone()).unwrap();
    assert_eq!(loaded.roots(), &[game]);
    loaded.forget(0).unwrap();
    assert!(Library::load(file).unwrap().roots().is_empty());
    assert_eq!(fs::read_to_string(config).unwrap(), "示例");
}

#[test]
fn invalid_library_is_preserved() {
    let dir = Sandbox::new();
    let file = dir.0.join("instances.json");
    fs::write(&file, "invalid").unwrap();
    assert!(Library::load(file.clone()).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "invalid");
}

#[test]
fn lists_only_worlds_with_level_data() {
    let dir = Sandbox::new();
    let world = dir.0.join("saves/基地");
    fs::create_dir_all(&world).unwrap();
    fs::create_dir_all(dir.0.join("saves/other")).unwrap();
    fs::write(world.join("level.dat"), "data").unwrap();
    assert_eq!(Section::Saves.entries(&dir.0).unwrap(), [world]);
    assert!(Section::Config.entries(&dir.0).unwrap().is_empty());
}

#[test]
fn backup_keeps_nested_data_and_rejects_recursion() {
    let dir = Sandbox::new();
    let source = dir.0.join("我的世界");
    let region = source.join("region");
    fs::create_dir_all(&region).unwrap();
    fs::write(region.join("test.mca"), [0, 1, 255]).unwrap();
    assert!(backup::create(&source, &region).is_err());
    assert!(backup::create(&source, &source).is_err());
    let saved = backup::create(&source, &dir.0).unwrap();
    assert_eq!(
        fs::read(saved.join("region/test.mca")).unwrap(),
        [0, 1, 255]
    );
    assert!(region.join("test.mca").exists());
}
