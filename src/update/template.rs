use super::{Mode, Plan, files, layout};
use anyhow::{Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// 由新版提供启动器元数据，避免残留旧 Java 补丁与库。
pub(super) fn launcher(plan: &Plan, root: &Path) -> Result<PathBuf> {
    let source = layout::prism(&plan.new_game)?;
    fs::create_dir(root)?;
    for entry in ["libraries", "patches", "mmc-pack.json", "icon.png"] {
        if source.join(entry).try_exists()? {
            files::copy(&source.join(entry), &root.join(entry), &[])?;
        }
    }
    let config = source.join("instance.cfg");
    let original = if config.try_exists()? {
        fs::read_to_string(config)?
    } else {
        "[General]\nInstanceType=OneSix".into()
    };
    let mut lines: Vec<_> = original
        .lines()
        .filter(|line| !line.starts_with("name="))
        .collect();
    let name = format!(
        "name={}",
        plan.output
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .trim_end_matches("-导入.zip")
    );
    let index = lines
        .iter()
        .position(|line| *line == "[General]")
        .map_or(0, |i| i + 1);
    lines.insert(index, &name);
    fs::write(root.join("instance.cfg"), lines.join("\n"))?;
    Ok(root.join(plan.new_game.file_name().context("缺少游戏目录名")?))
}

pub(super) fn clone_game(plan: &Plan, old: &Path, game: &Path) -> Result<()> {
    let mut replace = vec!["mods", "config", "serverutilities", "scripts", "resources"];
    let server = plan.request.mode == Mode::Server;
    if server {
        replace.extend([
            "libraries",
            "java9args.txt",
            "lwjgl3ify-forgePatches.jar",
            "startserver-java9.bat",
            "startserver-java9.sh",
            "startserver.bat",
            "startserver.sh",
        ]);
    }
    let skip: Vec<_> = replace.iter().map(|s| s.to_string()).collect();
    files::copy(old, game, &skip)?;
    for dir in replace {
        if plan.new_game.join(dir).try_exists()? {
            let ignore =
                if server && dir == "config" && old.join("config/JourneyMapServer").is_dir() {
                    vec!["JourneyMapServer".to_owned()]
                } else {
                    vec![]
                };
            files::copy(&plan.new_game.join(dir), &game.join(dir), &ignore)?;
        }
    }
    let uuid = "config/JourneyMapServer";
    if server && old.join(uuid).is_dir() {
        files::copy(&old.join(uuid), &game.join(uuid), &[])?;
    }
    Ok(())
}
