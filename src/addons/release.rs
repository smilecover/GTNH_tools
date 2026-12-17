use super::{Asset, Kind, MAX_SIZE, web};
use crate::wiki::Item;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

fn project(item: &Item) -> Option<(String, String)> {
    let url = web::url(&item.link)?;
    let mut parts = url.path_segments()?;
    let (first, second) = (parts.next()?, parts.next()?);
    for part in [first, second] {
        if part.is_empty()
            || part.starts_with('.')
            || !part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        {
            return None;
        }
    }
    let api = match url.domain()? {
        "github.com" if !matches!(parts.next(), Some("issues" | "actions" | "pull")) => {
            format!("https://api.github.com/repos/{first}/{second}/releases/latest")
        }
        "modrinth.com" if matches!(first, "mod" | "resourcepack") => format!(
            "https://api.modrinth.com/v2/project/{second}/version?game_versions=%5B%221.7.10%22%5D"
        ),
        _ => return None,
    };
    Some((format!("https://{}/{first}/{second}", url.domain()?), api))
}

pub fn supports(item: &Item) -> bool {
    project(item).is_some()
}

pub fn available(kind: Kind, item: &Item) -> Result<Vec<Asset>> {
    let (source, api) = project(item).context("请在浏览器中打开项目页")?;
    let data: Value = serde_json::from_slice(&web::fetch(&api, 6_000_000)?)?;
    decode(kind, item, &source, &data)
}

pub(super) fn decode(kind: Kind, item: &Item, source: &str, data: &Value) -> Result<Vec<Asset>> {
    let github = source.starts_with("https://github.com/");
    let (release, version, files, key, download) = if github {
        (data, "tag_name", "assets", "name", "browser_download_url")
    } else {
        let release = data
            .as_array()
            .and_then(|versions| {
                versions.iter().find(|v| {
                    v["version_type"] == "release"
                        && (kind == Kind::Pack
                            || v["loaders"]
                                .as_array()
                                .is_some_and(|a| a.iter().any(|l| l == "forge")))
                })
            })
            .context("没有找到适用于 MC 1.7.10 的正式发布")?;
        (release, "version_number", "files", "filename", "url")
    };
    let mut choices = vec![];
    for f in release[files].as_array().context("发布信息中没有文件")? {
        let Some(name) = f[key].as_str() else {
            continue;
        };
        let lower = name.to_lowercase();
        if !lower.ends_with(&format!(".{}", kind.extension()))
            || ["-dev", "-sources", "-javadoc", "-api.", "-test", "-deobf"]
                .iter()
                .any(|s| lower.contains(s))
            || f["size"].as_u64().unwrap_or_default() > MAX_SIZE
        {
            continue;
        }
        let Some(link) = f[download].as_str() else {
            continue;
        };
        if github
            && !link
                .to_lowercase()
                .starts_with(&format!("{}/releases/download/", source.to_lowercase()))
        {
            continue;
        }
        if !github && !link.starts_with("https://cdn.modrinth.com/data/") {
            continue;
        }
        let digest = if github {
            f["digest"].as_str().unwrap_or_default().to_string()
        } else {
            f["hashes"]["sha512"]
                .as_str()
                .map(|v| format!("sha512:{v}"))
                .unwrap_or_default()
        };
        choices.push(Asset {
            kind,
            name: item.name.clone(),
            project: source.into(),
            version: release[version].as_str().context("缺少版本号")?.into(),
            filename: name.into(),
            download: link.into(),
            digest,
        });
    }
    ensure!(
        !choices.is_empty(),
        "未找到可直接安装的正式文件，请查看项目页的版本和前置要求。"
    );
    Ok(choices)
}
