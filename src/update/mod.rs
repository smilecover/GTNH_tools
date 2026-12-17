//! 更新分为检查、构建、发布。所有复制都在独立目录完成，旧实例始终只读。
mod archive;
mod build;
pub mod download;
mod export;
mod files;
mod inspect;
mod layout;
mod publish;
mod rules;
mod template;
pub mod version;

use anyhow::Result;
use std::path::PathBuf;
use tempfile::TempDir;

pub use inspect::inspect;
pub use layout::needs_import;
pub use publish::Outcome;
pub use rules::choices;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Local,
    Online,
    Server,
}

#[derive(Clone)]
pub struct Request {
    pub old: PathBuf,
    pub package: PathBuf,
    pub mode: Mode,
    pub clone_old: bool,
    pub selected: Vec<String>,
    pub from: String,
    pub to: String,
}

pub struct Plan {
    pub request: Request,
    pub new_game: PathBuf,
    pub output: PathBuf,
    pub separate: bool,
    pub selected: Vec<String>,
    pub conflicts: Vec<String>,
    pub required: u64,
    pub free: u64,
    pub worlds: Vec<String>,
    // 保持预览时解压的文件有效，取消或完成时自动清理。
    _extraction: Option<TempDir>,
}

impl Plan {
    pub fn exporting(&self) -> bool {
        self.separate && self.output.extension().is_some_and(|e| e == "zip")
    }

    fn protect_worlds(&self) -> Result<()> {
        if !self.separate && self.selected.iter().any(|p| p == "saves") {
            let existing = crate::instance::Section::Saves.entries(&self.new_game)?;
            anyhow::ensure!(
                existing.is_empty(),
                "新版目录已有 {} 个单机世界。为避免替换已有存档，请另行导入空白新版，或检查是否选反了两个目录。",
                existing.len()
            );
        }
        Ok(())
    }

    pub fn run(self, progress: &dyn Fn(&str)) -> Result<Outcome> {
        build::run(self, progress)
    }
}

pub fn size(bytes: u64) -> String {
    format!("{:.2} GB", bytes as f64 / 1_000_000_000.0)
}

#[cfg(test)]
mod tests;
