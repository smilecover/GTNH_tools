use super::{Wizard, theme};
use crate::update::{Mode, version};
use eframe::egui::{TextEdit, Ui};
use rfd::FileDialog;
use std::path::PathBuf;

impl Wizard {
    pub(super) fn package(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading(if self.request.mode == Mode::Server {
                "服务端更新"
            } else {
                "客户端更新"
            });
            ui.label(format!(
                "当前实例    {}",
                crate::instance::name(&self.request.old)
            ))
            .on_hover_text(self.request.old.display().to_string());
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("当前 GTNH 版本");
            if ui
                .add(
                    TextEdit::singleline(&mut self.request.from)
                        .desired_width(95.)
                        .hint_text("如 2.8.4"),
                )
                .changed()
            {
                self.online.reset_choice(&mut self.request);
                self.error.clear();
            }
            ui.label("请对照游戏主菜单核实");
        });
        ui.horizontal_wrapped(|ui| {
            let old = self.online.manual;
            ui.selectable_value(&mut self.online.manual, false, "在线下载（推荐）");
            ui.selectable_value(&mut self.online.manual, true, "已有 ZIP 或已安装新版");
            if old != self.online.manual {
                self.request.package.clear();
                self.request.to.clear();
                self.error.clear();
            }
        });
        if self.online.manual {
            self.local_package(ui);
        } else {
            self.online.show(ui, &mut self.request, &mut self.error);
        }
        if !self.online.manual || self.request.package.is_file() || self.request.clone_old {
            let message = if crate::update::needs_import(&self.request) {
                "将自动生成含迁移数据的私人 ZIP。完成后拖入支持 Prism 格式的启动器，导入为新实例。"
            } else {
                "自动在当前实例旁创建新版，保留旧实例和备份。无需选择文件夹。"
            };
            ui.colored_label(theme::TEAL, message);
        }
    }

    fn local_package(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("使用本地 ZIP").clicked() {
                self.choose(
                    FileDialog::new()
                        .add_filter("GTNH ZIP", &["zip"])
                        .pick_file(),
                );
            }
            if ui.button("使用已安装的新版").clicked() {
                self.choose(
                    FileDialog::new()
                        .set_title("选择新版，旧版已自动确定")
                        .pick_folder(),
                );
            }
            ui.label("目标版本");
            ui.add(
                TextEdit::singleline(&mut self.request.to)
                    .desired_width(95.)
                    .hint_text("如 2.9.2"),
            );
        });
        if !self.request.package.as_os_str().is_empty() {
            ui.label(format!("新版来源    {}", self.request.package.display()));
        }
        ui.label("只使用可信的完整 Prism 或服务端 ZIP。选择已安装的新版时，请选择独立的新实例。");
    }

    fn choose(&mut self, path: Option<PathBuf>) {
        if let Some(path) = path {
            self.request.to = version::guess(&path);
            self.request.package = path;
            self.error.clear();
        }
    }
}
