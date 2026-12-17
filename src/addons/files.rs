use super::{Asset, Installed, Kind, sha};
use crate::backup::is_link;
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::{Cursor, Write},
    path::Path,
};
use zip::ZipArchive;

pub(super) fn family(name: &str) -> String {
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    stem.to_ascii_lowercase()
        .split(['-', '_', '.'])
        .take_while(|s| {
            !s.trim_start_matches('v')
                .starts_with(|c: char| c.is_ascii_digit())
        })
        .collect::<Vec<_>>()
        .join("-")
}

fn valid(name: &str, kind: Kind) -> bool {
    !name.starts_with('.')
        && !name.contains(['/', '\\', ':', '\0'])
        && name.len() < 210
        && name
            .to_lowercase()
            .ends_with(&format!(".{}", kind.extension()))
}

fn verify(asset: &Asset, bytes: &[u8]) -> Result<()> {
    let archive = ZipArchive::new(Cursor::new(bytes)).context("下载内容不是有效的 JAR 或 ZIP")?;
    let ok = match asset.kind {
        Kind::Mod => archive
            .file_names()
            .flatten()
            .any(|s| s.ends_with(".class")),
        Kind::Pack => {
            archive.file_names().flatten().any(|s| s == "pack.mcmeta")
                && archive
                    .file_names()
                    .flatten()
                    .any(|s| s.starts_with("assets/"))
        }
    };
    ensure!(ok, "压缩包结构不适合直接安装，请查看作者说明。");
    Ok(())
}

pub(super) fn apply(
    root: &Path,
    asset: Asset,
    bytes: Vec<u8>,
    automatic: bool,
    mut records: Vec<Installed>,
    save: impl FnOnce(&[Installed]) -> Result<()>,
) -> Result<String> {
    ensure!(valid(&asset.filename, asset.kind), "文件名不安全");
    verify(&asset, &bytes)?;
    let folder = root.join(asset.kind.folder());
    if !folder.try_exists()? {
        fs::create_dir(&folder)?;
    }
    ensure!(
        !is_link(&fs::symlink_metadata(&folder)?),
        "目标文件夹是链接，已停止安装"
    );
    let target = folder.join(&asset.filename);
    let previous = records.iter().position(|r| {
        r.asset.project == asset.project
            && r.asset.kind == asset.kind
            && family(&r.asset.filename) == family(&asset.filename)
    });
    let mut saved = None;
    if let Some(i) = previous {
        let record = records.remove(i);
        ensure!(valid(&record.asset.filename, asset.kind), "安装记录无效");
        let old = folder.join(record.asset.filename);
        if old.try_exists()? {
            ensure!(
                !is_link(&fs::symlink_metadata(&old)?) && sha(&fs::read(&old)?) == record.checksum,
                "本地文件已被修改，已停止替换"
            );
            saved = Some((
                old,
                tempfile::Builder::new()
                    .prefix("GTNH-addon-")
                    .tempdir_in(root)?,
            ));
        }
    }
    for entry in fs::read_dir(&folder)? {
        let path = entry?.path();
        if saved.as_ref().is_some_and(|(old, _)| old == &path) {
            continue;
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        ensure!(
            !valid(&name, asset.kind) || family(&name) != family(&asset.filename),
            "已存在同名或同系列文件 {name}，请先检查，避免重复安装。"
        );
    }
    let mut tmp = tempfile::NamedTempFile::new_in(&folder)?;
    tmp.write_all(&bytes)?;
    tmp.as_file().sync_all()?;
    let backup = if let Some((old, dir)) = saved {
        let path = dir.keep().join(old.file_name().context("旧文件名无效")?);
        fs::rename(&old, &path).context("请退出游戏后再更新")?;
        Some((old, path))
    } else {
        None
    };
    records.push(Installed {
        asset,
        checksum: sha(&bytes),
        automatic,
    });
    let result = tmp
        .persist_noclobber(&target)
        .map_err(anyhow::Error::from)
        .and_then(|_| {
            save(&records).inspect_err(|_| {
                let _ = fs::remove_file(&target);
            })
        });
    if result.is_err()
        && let Some((old, path)) = &backup
    {
        fs::rename(path, old).with_context(|| format!("旧文件保存在 {}", path.display()))?;
    }
    result?;
    let mut msg = format!("已安装 {}", target.display());
    if let Some((_, path)) = backup {
        msg.push_str(&format!("，原文件保存在 {}", path.display()));
    }
    Ok(msg)
}
