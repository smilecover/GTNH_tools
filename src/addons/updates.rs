use super::{Asset, Installed, available, files::family, install, installed};
use crate::wiki::{Catalog, Item};
use anyhow::{Result, ensure};
use std::path::Path;

pub fn check(root: &Path, allow_install: bool) -> Result<Vec<String>> {
    let mut messages = vec![];
    let catalog = Catalog::load();
    for record in installed(root)? {
        let status = match check_one(root, &record, allow_install, &catalog) {
            Ok(text) => text,
            Err(e) => format!("跳过，{e:#}"),
        };
        messages.push(format!("{}  ·  {status}", record.asset.name));
    }
    Ok(messages)
}

fn check_one(
    root: &Path,
    record: &Installed,
    allow_install: bool,
    catalog: &Catalog,
) -> Result<String> {
    let old = &record.asset;
    let path = root.join(old.kind.folder()).join(&old.filename);
    ensure!(path.is_file(), "原文件已移动或停用");
    let item = Item {
        name: old.name.clone(),
        link: old.project.clone(),
        details: String::new(),
    };
    let choices = available(old.kind, &item)?;
    let next = matching(old, choices)?;
    if next.version == old.version && (next.digest.is_empty() || next.digest == old.digest) {
        return Ok("已是当前发布版".into());
    }
    if !record.automatic || !allow_install {
        return Ok(format!("发现 {}，请查看发布文件", next.version));
    }
    // 页面可增删推荐项目，但不能将已有订阅重定向到另一个作者。
    let project = old.project.to_ascii_lowercase();
    ensure!(
        catalog.entries(old.kind).iter().any(|item| {
            let link = item.link.to_ascii_lowercase();
            link == project || link.starts_with(&format!("{project}/"))
        }),
        "推荐目录已找不到原项目，自动更新暂停，请核对来源"
    );
    ensure!(
        next.version != old.version,
        "同版本校验值发生变化，请手动核对"
    );
    install(root, next, true)
}

pub(super) fn matching(old: &Asset, choices: Vec<Asset>) -> Result<Asset> {
    let mut found = choices.into_iter().filter(|a| {
        a.project == old.project
            && a.kind == old.kind
            && family(&old.filename) == family(&a.filename)
    });
    let next = found
        .next()
        .ok_or_else(|| anyhow::anyhow!("文件名已变化，请手动选择版本"))?;
    ensure!(found.next().is_none(), "有多个候选文件，请手动选择版本");
    Ok(next)
}
