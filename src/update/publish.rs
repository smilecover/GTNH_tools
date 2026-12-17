use anyhow::{Context, Result, ensure};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct Outcome {
    pub game: PathBuf,
    pub backup: PathBuf,
    pub can_undo: bool,
}

impl Outcome {
    /// 撤销后仍保留更新后的内容，包括用户测试时新建的存档。
    pub fn undo(&mut self) -> Result<()> {
        ensure!(self.can_undo, "这个实例无需撤销，请直接从启动器选择旧版。");
        swap(
            &self.game,
            &self.backup.join("before"),
            &self.backup.join("after"),
        )?;
        self.can_undo = false;
        Ok(())
    }
}

pub fn install(staged: &Path, destination: &Path, backup: &Path, separate: bool) -> Result<()> {
    if separate {
        ensure!(
            !destination.try_exists()?,
            "副本位置已被占用，请返回重新检查。"
        );
        fs::rename(staged, destination).context("无法创建新实例，请检查权限并退出启动器")?;
    } else {
        swap(destination, staged, &backup.join("before"))?;
    }
    Ok(())
}

fn swap(current: &Path, replacement: &Path, saved: &Path) -> Result<()> {
    ensure!(
        replacement.is_dir() && !saved.try_exists()?,
        "目录状态已变化，请检查备份位置。"
    );
    fs::rename(current, saved)
        .context("无法移动游戏目录，请退出游戏和启动器，关闭占用文件的程序再试")?;
    if let Err(error) = fs::rename(replacement, current) {
        fs::rename(saved, current).with_context(|| {
            format!(
                "切换失败，自动恢复也失败。请勿启动游戏，将 {} 手动移回 {}",
                saved.display(),
                current.display()
            )
        })?;
        anyhow::bail!("切换失败，已恢复原目录。{error}");
    }
    Ok(())
}
