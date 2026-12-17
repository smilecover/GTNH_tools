use super::{Wizard, defaults, theme};
use crate::update::{self, Mode};
use eframe::egui::Ui;

impl Wizard {
    pub(super) fn data(&mut self, ui: &mut Ui) {
        let req = &mut self.request;
        ui.horizontal(|ui| {
            ui.heading("要带走哪些数据？");
            if ui.button("恢复推荐选择").clicked() {
                req.selected = defaults(req.mode);
            }
        });
        ui.label("不确定就保留推荐选择。灰色的缺失项会自动跳过，旧版模组和整套配置不会覆盖新版。");
        if req.mode == Mode::Server {
            ui.colored_label(
                theme::TEAL,
                "自动读取 level-name 并迁移对应世界。启动脚本默认使用新版。",
            );
        }
        for item in update::choices(req.mode) {
            let exists = req.old.join(item.path).exists();
            let mut checked = exists && req.selected.iter().any(|s| s == item.path);
            let editable = exists && !matches!(item.path, "saves" | "server.properties");
            let suffix = if exists {
                item.path
            } else {
                "未找到，自动跳过"
            };
            ui.add_enabled_ui(editable, |ui| {
                if ui
                    .checkbox(&mut checked, format!("{}    ·    {suffix}", item.title))
                    .changed()
                {
                    req.selected.retain(|s| s != item.path);
                    if checked {
                        req.selected.push(item.path.into());
                    }
                }
            });
        }
    }

    pub(super) fn review(&self, ui: &mut Ui) {
        let Some(plan) = &self.plan else { return };
        let req = &plan.request;
        ui.heading(format!("GTNH  {}   →   {}", req.from, req.to));
        ui.label(format!("旧版（保留）    {}", req.old.display()));
        ui.label(format!("新版来源    {}", req.package.display()));
        let action = if plan.exporting() {
            ui.colored_label(
                theme::TEAL,
                "生成含个人数据的 ZIP，完成后需导入启动器。请勿分享。",
            );
            "私人导入包"
        } else if plan.separate {
            "新建副本"
        } else {
            "更新位置"
        };
        ui.label(format!("{action}    {}", plan.output.display()));
        ui.label(format!(
            "预计需要 {}，磁盘可用 {}。备份会放在更新位置旁的 GTNH-backup 文件夹中。",
            update::size(plan.required),
            update::size(plan.free)
        ));
        ui.separator();
        if !plan.worlds.is_empty() {
            ui.colored_label(
                theme::TEAL,
                format!(
                    "将带走 {} 个世界    {}",
                    plan.worlds.len(),
                    plan.worlds.join("、")
                ),
            );
        } else if req.mode == Mode::Local {
            ui.colored_label(
                theme::RED,
                "未检测到含 level.dat 的单机世界。如果你有存档，请先返回检查旧版目录。",
            );
        }
        if req.clone_old {
            ui.label("副本会换成新版的模组、配置、脚本、资源和 ServerUtilities。旧版额外模组、汉化和自定义配置须重新核对。");
        } else {
            if !plan.conflicts.is_empty() {
                ui.colored_label(
                    theme::RED,
                    format!(
                        "下列同名文件或目录会整体替换，不会合并。请确认新版没有要保留的进度。\n{}",
                        plan.conflicts.join("、")
                    ),
                );
            }
            ui.label(format!("迁移项目    {}", plan.selected.join("、")));
        }
        if !plan.separate {
            ui.label("切换前的新版目录会完整保留在备份的 before 文件夹。完成页可撤销这次切换。");
        }
    }
}
