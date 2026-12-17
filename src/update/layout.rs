use super::{Mode, Request, files};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn prism(game: &Path) -> Result<&Path> {
    let folder = game.parent().context("找不到启动器实例目录")?;
    ensure!(
        matches!(
            game.file_name().and_then(|s| s.to_str()),
            Some(".minecraft" | "minecraft")
        ) && folder.join("mmc-pack.json").is_file(),
        "自动创建副本需要 Prism 或 MultiMC 的完整实例。其他启动器请先导入新版 ZIP，再选择「已安装的新版」。"
    );
    Ok(folder)
}

pub fn validate(game: &Path, server: bool) -> Result<()> {
    files::check(game)?;
    ensure!(
        game.join("config").is_dir() && game.join("mods").is_dir(),
        "{} 缺少 mods 或 config。请在启动器里打开正确的游戏文件夹。",
        game.display()
    );
    let has_mod = fs::read_dir(game.join("mods"))?
        .filter_map(Result::ok)
        .any(|e| {
            e.path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("jar"))
        });
    ensure!(
        has_mod,
        "没有找到模组文件。请先完整安装并启动新版，检查目录 {}",
        game.display()
    );
    let is_server = [
        "server.properties",
        "startserver.bat",
        "startserver-java9.bat",
        "startserver.sh",
        "startserver-java9.sh",
    ]
    .iter()
    .any(|name| game.join(name).is_file());
    ensure!(
        is_server == server,
        "客户端和服务端类型不匹配。请检查玩法和安装包类型。"
    );
    ensure!(
        !game.join("versions").is_dir() && !game.join("instances").is_dir(),
        "这里像是启动器的共享目录。请开启版本隔离，再选具体版本的游戏目录。"
    );
    Ok(())
}

pub fn needs_import(req: &Request) -> bool {
    req.mode != Mode::Server && prism(&req.old).is_err()
}

pub fn destination(req: &Request, separate: bool) -> Result<PathBuf> {
    if !separate {
        return crate::instance::locate(&req.package).map_err(Into::into);
    }
    let export = needs_import(req);
    let old = if req.mode == Mode::Server || export {
        &req.old
    } else {
        prism(&req.old)?
    };
    let parent = old.parent().context("无法确定副本位置")?;
    let name = format!("GTNH-{}", req.to.trim());
    for i in 0..1000 {
        let mut path = if i == 0 {
            parent.join(&name)
        } else {
            parent.join(format!("{name}-{i}"))
        };
        if export {
            path.as_mut_os_string().push("-导入.zip");
        }
        if !path.try_exists()? {
            return Ok(path);
        }
    }
    anyhow::bail!("已有大量同名实例，请先整理实例目录。")
}
