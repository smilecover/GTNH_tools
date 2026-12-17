use super::template::{clone_game, launcher};
use super::{Mode, Outcome, Plan, files, layout, publish};
use anyhow::{Context, Result, ensure};
use std::fs;

pub fn run(plan: Plan, progress: &dyn Fn(&str)) -> Result<Outcome> {
    let parent = plan.output.parent().context("目标位置无效")?;
    ensure!(
        fs4::available_space(parent)? >= plan.required,
        "剩余空间已变化，请重新检查。"
    );
    files::independent(&plan.request.old, &plan.new_game)?;
    plan.protect_worlds()?;
    progress("1 / 3   正在完整备份旧游戏目录，大型世界可能需要几分钟");
    let backup = tempfile::Builder::new()
        .prefix("GTNH-backup-")
        .tempdir_in(parent)?;
    let old = backup.path().join("old");
    files::copy_progress(&plan.request.old, &old, &[], progress)?;
    let backup = backup.keep();

    progress("2 / 3   正在准备新版和迁移个人数据");
    let stage = tempfile::Builder::new()
        .prefix(".gtnh-stage-")
        .tempdir_in(parent)?;
    let root = stage.path().join("ready");
    let game = if plan.separate && plan.request.mode != Mode::Server {
        launcher(&plan, &root)?
    } else {
        root.clone()
    };

    if plan.request.clone_old {
        clone_game(&plan, &old, &game)?;
    } else {
        files::copy_progress(&plan.new_game, &game, &plan.selected, progress)?;
        for path in &plan.selected {
            progress(&format!("正在迁移 {path}"));
            files::copy_progress(&old.join(path), &game.join(path), &[], progress)?;
        }
    }
    layout::validate(&game, plan.request.mode == Mode::Server)?;
    for world in &plan.worlds {
        let dir = if plan.request.mode == Mode::Server {
            game.join(world)
        } else {
            game.join("saves").join(world)
        };
        ensure!(
            dir.join("level.dat").is_file(),
            "未能验证存档 {world}，已停止更新。"
        );
    }
    progress("3 / 3   正在保存更新记录并切换目录");
    let installed = if game == root || plan.exporting() {
        plan.output.clone()
    } else {
        plan.output.join(game.strip_prefix(&root)?)
    };
    let report = format!(
        "GTNH {} → {}\n旧版 {}\n新版 {}\nold 为旧游戏目录副本。before 为切换前的新版目录（如有）。\n迁移清单 {}\n",
        plan.request.from,
        plan.request.to,
        plan.request.old.display(),
        installed.display(),
        plan.selected.join(", ")
    );
    fs::write(backup.join("更新记录.txt"), report)?;
    plan.protect_worlds()?;
    if plan.exporting() {
        progress("正在生成包含个人数据的新版导入包");
        super::export::write(&root, &plan.output)?;
    } else {
        publish::install(&root, &plan.output, &backup, plan.separate)
            .with_context(|| format!("切换失败，旧版副本保存在 {}", backup.display()))?;
    }
    Ok(Outcome {
        game: installed,
        backup,
        can_undo: !plan.separate,
    })
}
