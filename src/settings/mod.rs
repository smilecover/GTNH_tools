mod rules;
pub mod su;

use crate::wiki::Page;
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Switch {
    pub title: String,
    pub file: String,
    pub key: String,
    pub value: Option<bool>,
}

pub fn list(root: &Path, page: &Page) -> Vec<Switch> {
    let mut items = rules::discover(page);
    let client = !root.join("server.properties").exists();
    if !client {
        items.retain(|s| !s.file.to_lowercase().contains("client"));
    }
    for item in &mut items {
        item.value = item.read(root).ok().map(|(_, _, value)| value);
    }
    let modern = items
        .iter()
        .any(|s| s.key.contains("Activate Pollution") && s.value.is_some());
    items.retain(|s| s.key != "EnablePollution" || !modern);
    items
}

impl Switch {
    fn path(&self, root: &Path) -> Result<PathBuf> {
        let rel = Path::new(&self.file);
        ensure!(
            self.file.starts_with("config/")
                && self.file.ends_with(".cfg")
                && !self.file.contains([':', '\\'])
                && rel
                    .components()
                    .all(|c| matches!(c, std::path::Component::Normal(_))),
            "配置路径无效"
        );
        let mut path = root.to_owned();
        for part in rel {
            path.push(part);
            ensure!(
                !crate::backup::is_link(&fs::symlink_metadata(&path)?),
                "不修改链接目录或文件"
            );
        }
        ensure!(fs::metadata(&path)?.len() < 8_000_000, "配置文件过大");
        Ok(path)
    }

    fn read(&self, root: &Path) -> Result<(String, usize, bool)> {
        let text = fs::read_to_string(self.path(root)?)?;
        let prefix = format!("B:{}", self.key);
        let mut matches = Vec::new();
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            let trimmed = line.trim_start_matches('\u{feff}').trim_start();
            if let Some((key, value)) = trimmed.split_once('=')
                && key.trim_end() == prefix
            {
                let v = value.trim_start();
                let raw = v
                    .split([' ', '\t', '#', '\n', '\r'])
                    .next()
                    .unwrap_or_default();
                let current = raw.to_ascii_lowercase().parse::<bool>()?;
                matches.push((offset + line.len() - v.len(), current));
            }
            offset += line.len();
        }
        ensure!(matches.len() == 1, "配置项缺失或重复，已停止修改");
        Ok((text, matches[0].0, matches[0].1))
    }

    pub fn toggle(&self, root: &Path) -> Result<PathBuf> {
        let (mut text, at, value) = self.read(root)?;
        ensure!(self.value == Some(value), "配置已变化，请刷新后重试");
        let path = self.path(root)?;
        let mut backup = tempfile::Builder::new()
            .prefix("GTNH-config-")
            .suffix(".bak")
            .tempfile_in(root)?;
        backup.write_all(text.as_bytes())?;
        let (_, saved) = backup.keep()?;
        let new_value = if value { "false" } else { "true" };
        text.replace_range(at..at + value.to_string().len(), new_value);
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().context("配置目录无效")?)?;
        temp.write_all(text.as_bytes())?;
        temp.persist(&path)?;
        Ok(saved)
    }
}

#[cfg(test)]
mod tests;
