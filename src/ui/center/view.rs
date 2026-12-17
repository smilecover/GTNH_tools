use super::{Hub, theme};
use crate::wiki::{self, Kind};
use eframe::egui::{self, Context, Frame, RichText, ScrollArea};

impl Hub {
    pub(in crate::ui) fn show(&mut self, ctx: &Context) -> bool {
        self.poll(ctx);
        if ctx.input(|i| i.viewport().close_requested())
            && self.job.is_none()
            && self.su.as_ref().is_some_and(|editor| editor.keep_editing())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        let mut open = true;
        egui::CentralPanel::default()
            .frame(Frame::none().fill(theme::PAPER).inner_margin(22.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(self.job.is_none(), egui::Button::new("返回实例"))
                        .clicked()
                    {
                        open = self.su.as_ref().is_some_and(|editor| editor.keep_editing());
                    }
                    ui.label(RichText::new("维基助手").size(22.0).strong());
                    if self.refresh.is_some() {
                        ui.spinner();
                        ui.label("同步维基中…");
                    } else if ui.button("立即同步").clicked() {
                        self.sync(true);
                    }
                    ui.hyperlink_to("中文维基", wiki::TOPICS[5].chinese());
                });
                ui.add(egui::Label::new(self.root.display().to_string()).truncate());
                ui.horizontal_wrapped(|ui| {
                    for (i, label) in [
                        "推荐模组",
                        "资源包",
                        "快捷配置",
                        "已安装",
                        "维基指南",
                        "ServerUtilities",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let active = self.tab == i;
                        let color = if active {
                            egui::Color32::WHITE
                        } else {
                            theme::INK
                        };
                        if ui
                            .selectable_label(active, RichText::new(*label).color(color))
                            .clicked()
                        {
                            self.tab = i;
                            self.query.clear();
                            self.files.clear();
                        }
                    }
                });
                ui.separator();
                if !self.error.is_empty() {
                    ui.colored_label(theme::RED, &self.error);
                }
                if self.job.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("正在检查发布信息或下载文件，请保持游戏关闭。");
                    });
                }
                if self.tab != 3 && !self.messages.is_empty() {
                    ui.colored_label(theme::TEAL, "检查结果已保存到「已安装」页。");
                }
                match self.tab {
                    0 => self.browse(ui, Kind::Mod),
                    1 => self.browse(ui, Kind::Pack),
                    2 => ScrollArea::vertical().show(ui, |ui| self.config(ui)).inner,
                    3 => ScrollArea::vertical().show(ui, |ui| self.managed(ui)).inner,
                    5 => self.server_utilities(ui),
                    _ => self.guides(ui),
                }
            });
        open
    }
}
