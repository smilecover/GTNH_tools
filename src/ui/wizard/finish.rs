use super::{Wizard, theme};
use crate::update::Mode;
use eframe::egui::Ui;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult};

impl Wizard {
    pub(super) fn finish(&mut self, ui: &mut Ui) {
        let Some(result) = &mut self.result else {
            return;
        };
        if result.game.is_file() {
            ui.heading("已生成含迁移数据的新版导入包");
            ui.label(result.game.display().to_string());
            ui.label(format!("旧版备份    {}", result.backup.display()));
            if ui.button("打开导入包所在文件夹").clicked()
                && let Some(folder) = result.game.parent()
            {
                super::super::actions::open_folder(folder)
                    .unwrap_or_else(|e| self.error = e.to_string());
            }
            ui.label("把这个 ZIP 拖入支持 Prism 格式的启动器（例如 HMCL），导入为独立实例。选好 Java 和内存后启动，核对存档、任务书和地图。");
            ui.colored_label(
                theme::RED,
                "导入包含个人数据，请勿分享。旧实例未修改。导入后可在主界面添加新版实例。",
            );
            return;
        }
        let restored = !result.can_undo && result.backup.join("after").exists();
        ui.heading(if restored {
            "已撤销，恢复到迁移前的状态"
        } else {
            "文件更新完成"
        });
        ui.label(format!("游戏目录    {}", result.game.display()));
        ui.label(format!("备份目录    {}", result.backup.display()));
        ui.horizontal(|ui| {
            for (title, folder) in [("打开游戏目录", &result.game), ("查看备份", &result.backup)]
            {
                if ui.button(title).clicked() {
                    super::super::actions::open_folder(folder)
                        .unwrap_or_else(|e| self.error = e.to_string());
                }
            }
            ui.hyperlink_to(
                "下载对应版本汉化",
                "https://github.com/GTNewHorizons/GTNH-Translations/releases",
            );
        });
        if restored {
            ui.label("刚才更新后的文件已保存到备份目录下的 after。");
            return;
        }
        ui.separator();
        ui.heading("第一次启动");
        ui.label("1. 如需中文，请把对应新版的汉化包解压到上方游戏目录。自装模组和自定义配置请逐项核对兼容性。");
        match self.request.mode {
            Mode::Server => {
                ui.label(
                    "2. 检查新版启动脚本、Java 路径和内存，再启动服务端。请玩家也更新到相同版本。",
                );
                ui.label("3. 核对缺失内容后，如控制台要求确认，输入 /fml confirm。确认玩家背包、权限和地图正常。");
            }
            Mode::Online => {
                ui.label("2. 重开启动器，选择新版和匹配的 Java。重新添加服务器地址后进入，检查地图、矿脉和快捷键。");
            }
            Mode::Local => {
                ui.label("2. 重开启动器并选择新版，检查 Java 和内存。MultiMC 用户还需核对新版 JVM 参数。");
                ui.label("3. 逐一打开世界，检查任务书、背包和地图，保存退出后再升级。缺失方块提示请先核对内容和备份，确认后无法直接降级。");
            }
        }
        ui.colored_label(
            theme::TEAL,
            "出错时先退出游戏，回到启动器选择原来的旧实例。不要用旧版加载升级过的存档。",
        );
        if result.can_undo && ui.button("撤销本次迁移").clicked() {
            let answer = MessageDialog::new()
                .set_buttons(MessageButtons::OkCancel)
                .set_title("恢复迁移前的新版目录")
                .set_description(
                    "请先退出游戏和启动器。当前新版将保留到备份的 after 文件夹，旧版不受影响。",
                )
                .show();
            if answer == MessageDialogResult::Ok
                && let Err(e) = result.undo()
            {
                self.error = format!("{e:#}");
            }
        }
    }
}
