use super::{Manager, theme};
use crate::instance::{self, Section};
use eframe::egui::{self, Button, Color32, Context, Frame, RichText, ScrollArea};

impl Manager {
    pub(super) fn sidebar(&mut self, ctx: &Context) {
        egui::SidePanel::left("library")
            .resizable(false)
            .exact_width(224.0)
            .frame(Frame::none().fill(theme::INK).inner_margin(18.0))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("GTNH  /  Tools")
                        .size(23.0)
                        .strong()
                        .color(theme::MINT),
                );
                ui.label(RichText::new("整合包管理器").color(Color32::LIGHT_GRAY));
                ui.add_space(18.0);
                let width = ui.available_width();
                ui.add_enabled_ui(self.library.is_ok(), |ui| {
                    if ui
                        .add_sized([width, 40.0], theme::primary("＋  添加实例"))
                        .clicked()
                    {
                        self.add_instance();
                    }
                });
                if ui
                    .add_sized(
                        [width, 36.0],
                        Button::new(RichText::new("中文维基").color(theme::MINT))
                            .fill(Color32::from_rgb(48, 82, 84)),
                    )
                    .clicked()
                {
                    self.reader = Some(super::reader::Reader::home());
                    ctx.request_repaint();
                }
                ui.add_space(12.0);
                let title = format!("本地实例   {}", self.roots().len());
                ui.label(RichText::new(title).size(13.0).color(Color32::LIGHT_GRAY));
                ScrollArea::vertical().show(ui, |ui| {
                    for index in 0..self.roots().len() {
                        let path = &self.roots()[index];
                        let label = RichText::new(instance::name(path)).color(Color32::WHITE);
                        let fill = if self.selected == index {
                            Color32::from_rgb(48, 82, 84)
                        } else {
                            theme::INK
                        };
                        let button = Button::new(label).fill(fill).rounding(6.0).truncate();
                        let response = ui
                            .add_sized([width, 38.0], button)
                            .on_hover_text(path.display().to_string());
                        if response.clicked() {
                            self.select(index, Section::Saves);
                        }
                    }
                });
            });
    }
}
