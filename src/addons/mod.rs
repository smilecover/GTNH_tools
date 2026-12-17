mod files;
mod release;
mod updates;
pub use release::{available, supports};
pub use updates::check;

use crate::wiki::{Kind, web};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha512};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const MAX_SIZE: u64 = 256 * 1024 * 1024;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Asset {
    pub kind: Kind,
    pub name: String,
    pub project: String,
    pub version: String,
    pub filename: String,
    pub download: String,
    pub digest: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Installed {
    pub asset: Asset,
    pub checksum: String,
    pub automatic: bool,
}

fn manifest(root: &Path) -> Result<PathBuf> {
    let id = sha(root.canonicalize()?.to_string_lossy().as_bytes());
    Ok(crate::library::settings_file()?
        .with_file_name("addons")
        .join(format!("{id}.json")))
}

pub fn installed(root: &Path) -> Result<Vec<Installed>> {
    let file = manifest(root)?;
    if !file.try_exists()? {
        return Ok(vec![]);
    }
    serde_json::from_slice(&fs::read(file)?).context("安装记录无法读取，已暂停自动更新")
}

pub fn save(root: &Path, records: &[Installed]) -> Result<()> {
    let file = manifest(root)?;
    let dir = file.parent().context("安装记录路径无效")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(&serde_json::to_vec_pretty(records)?)?;
    tmp.persist(file)?;
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

pub fn install(root: &Path, asset: Asset, automatic: bool) -> Result<String> {
    ensure!(
        !root.join("server.properties").exists(),
        "请使用客户端实例，服务端模组需要按服主要求单独安装。"
    );
    let bytes = download(&asset)?;
    ensure!(
        !automatic || !asset.digest.is_empty(),
        "没有作者发布渠道的校验值，不能自动更新。"
    );
    let records = installed(root)?;
    files::apply(root, asset, bytes, automatic, records, |next| {
        save(root, next)
    })
}

/// 本地文件没有可验证的发布源，只执行首次安装，不加入自动更新记录。
pub fn local(root: &Path, kind: Kind, path: &Path) -> Result<String> {
    ensure!(
        !root.join("server.properties").exists(),
        "本地导入仅支持客户端。"
    );
    ensure!(
        fs::metadata(path)?.len() <= MAX_SIZE,
        "请选择不超过 256 MB 的文件"
    );
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .context("文件名无法识别")?
        .to_owned();
    let asset = Asset {
        kind,
        name: filename.clone(),
        filename,
        project: String::new(),
        version: String::new(),
        download: String::new(),
        digest: String::new(),
    };
    files::apply(root, asset, fs::read(path)?, false, vec![], |_| Ok(()))
}

fn download(asset: &Asset) -> Result<Vec<u8>> {
    let bytes = web::fetch(&asset.download, MAX_SIZE)?;
    if !asset.digest.is_empty() {
        let digest = if asset.digest.starts_with("sha512:") {
            format!("sha512:{:x}", Sha512::digest(&bytes))
        } else {
            sha(&bytes)
        };
        ensure!(digest == asset.digest, "文件校验不一致，已中止安装");
    }
    Ok(bytes)
}

#[cfg(test)]
pub fn test_download(asset: Asset) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let bytes = download(&asset)?;
    let file = dir.path().join(asset.kind.folder()).join(&asset.filename);
    files::apply(dir.path(), asset, bytes, false, vec![], |_| Ok(()))?;
    ensure!(file.is_file(), "没有找到安装结果");
    Ok(())
}

#[cfg(test)]
mod tests;
