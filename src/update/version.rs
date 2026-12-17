use anyhow::{Result, ensure};
use std::path::Path;

/// 只从整合包名提取建议值，避免把 MC 1.7.10 或单个模组的版本当作 GTNH。
pub fn guess(path: &Path) -> String {
    let name = crate::instance::name(path);
    name.split(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|word| word.trim_matches('.'))
        .find(|word| word.starts_with("2.") && parse(word).is_ok())
        .unwrap_or_default()
        .to_owned()
}

pub(super) fn parse(input: &str) -> Result<(u32, u32, u32)> {
    let parts = input
        .trim()
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>();
    match parts.as_deref() {
        Ok(&[2, major, patch]) => Ok((2, major, patch)),
        Ok(&[2, major]) => Ok((2, major, 0)),
        _ => anyhow::bail!("请填 GTNH 版本号，例如 2.8.4。可在游戏主菜单或整合包文件名中查看。"),
    }
}

pub fn check(from: &str, to: &str) -> Result<()> {
    let old = parse(from)?;
    let new = parse(to)?;
    ensure!(
        new > old,
        "新版必须高于旧版。请检查新旧位置和版本号，切勿用旧版打开升级过的世界。"
    );
    ensure!(
        new.1 - old.1 <= 1,
        "请先更新到 2.{}.x，逐个进入所有世界并保存退出，再用这个中间版本继续更新。",
        old.1 + 1
    );
    Ok(())
}
