use super::*;
use std::fs;

const CFG: &str = "\u{feff}afk {\r\n B:enabled=false\r\n}\r\nranks {\r\n B:enabled=false # flag\r\n}\r\ncommands {\r\n B:ranks=true\r\n B:home=false\r\n}\r\nworld {\r\n B:chunk_claiming=false\r\n B:chunk_loading=false\r\n}\r\n";
const RANKS: &str = "// test\n[player]\npower: 1\nserverutilities.homes.max: 1\n[admin]\npower: 100\nserverutilities.homes.max: 3 # keep\n";

fn example() -> Result<tempfile::TempDir> {
    let dir = tempfile::tempdir()?;
    fs::create_dir_all(dir.path().join("serverutilities/server"))?;
    fs::write(dir.path().join(Source::Main.file()), CFG)?;
    fs::write(dir.path().join(Source::Ranks.file()), RANKS)?;
    Ok(dir)
}

fn edit(config: &mut Config, source: Source, group: &str, key: &str, value: &str) {
    config
        .fields(source)
        .iter_mut()
        .find(|f| f.group == group && f.key == key)
        .unwrap()
        .draft = value.into();
}

#[test]
fn preserves_sections_groups_comments_and_backups() -> Result<()> {
    let dir = example()?;
    let root = dir.path();
    let mut config = Config::load(root);
    config.loading()?;
    edit(
        &mut config,
        Source::Ranks,
        "admin",
        "serverutilities.homes.max",
        "20",
    );
    assert!(config.preview().is_err());
    edit(&mut config, Source::Main, "ranks", "enabled", "true");
    let backup = config.save(root)?;
    let main = fs::read_to_string(root.join(Source::Main.file()))?;
    assert_eq!(
        main,
        CFG.replace("chunk_claiming=false", "chunk_claiming=true")
            .replace("chunk_loading=false", "chunk_loading=true")
            .replace("false # flag", "true # flag")
    );
    assert_eq!(
        fs::read_to_string(root.join(Source::Ranks.file()))?,
        RANKS.replace("3 # keep", "20 # keep")
    );
    assert_eq!(fs::read_to_string(backup.join(Source::Main.file()))?, CFG);
    assert_eq!(
        fs::read_to_string(backup.join(Source::Ranks.file()))?,
        RANKS
    );
    Ok(())
}

#[test]
fn invalid_or_stale_rank_edits_leave_main_untouched() -> Result<()> {
    let dir = example()?;
    let root = dir.path();
    let mut config = Config::load(root);
    edit(&mut config, Source::Main, "ranks", "enabled", "true");
    edit(
        &mut config,
        Source::Ranks,
        "player",
        "serverutilities.homes.max",
        "30001",
    );
    assert!(config.save(root).is_err());
    edit(
        &mut config,
        Source::Ranks,
        "player",
        "serverutilities.homes.max",
        "30000",
    );
    fs::write(root.join(Source::Ranks.file()), "changed")?;
    assert!(config.save(root).is_err());
    assert_eq!(fs::read_to_string(root.join(Source::Main.file()))?, CFG);
    Ok(())
}

#[test]
fn ignores_lists_and_rejects_duplicates() -> Result<()> {
    let cfg = "world {\n S:items <\n B:chunk_claiming=true\n >\n B:chunk_claiming=false\n}\n";
    let doc = parse::document(Source::Main, cfg.into())?;
    assert_eq!(doc.fields.len(), 1);
    assert!(parse::document(Source::Main, cfg.repeat(2)).is_err());
    assert!(Value::Timer.valid("0s"));
    assert!(!Value::Timer.valid("5ss"));
    assert!(!Value::BackupTimer.valid("0m"));
    Ok(())
}

#[test]
#[ignore = "需要 target 下的官方配置样本"]
fn official_samples() -> Result<()> {
    let dir = example()?;
    let root = dir.path();
    fs::create_dir_all(root.join("serverutilities/client"))?;
    for (src, name) in [
        (Source::Main, "su-main.cfg"),
        (Source::Ranks, "su-ranks.txt"),
        (Source::Client, "su-client.cfg"),
    ] {
        fs::copy(Path::new("target").join(name), root.join(src.file()))?;
    }
    let mut config = Config::load(root);
    assert!(config.warnings.is_empty(), "{:?}", config.warnings);
    for doc in &config.docs {
        println!("{} {} 项", doc.source.file(), doc.fields.len());
    }
    config.loading()?;
    edit(&mut config, Source::Main, "commands", "home", "true");
    edit(&mut config, Source::Main, "ranks", "enabled", "true");
    edit(
        &mut config,
        Source::Ranks,
        "vip",
        "serverutilities.homes.cooldown",
        "25s",
    );
    edit(&mut config, Source::Client, "general", "item_nbt", "true");
    config.save(root)?;
    let saved = Config::load(root);
    assert_eq!(
        saved
            .doc(Source::Ranks)
            .unwrap()
            .get("vip", "serverutilities.homes.cooldown"),
        Some("25s")
    );
    assert!(saved.enabled("world", "chunk_claiming"));
    assert!(saved.enabled("commands", "home"));
    assert_eq!(
        saved
            .doc(Source::Client)
            .unwrap()
            .get("general", "item_nbt"),
        Some("true")
    );
    Ok(())
}
