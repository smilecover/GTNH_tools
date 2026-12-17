use super::{Manager, theme};
use crate::instance::{self, Section};
use eframe::egui::{Align, Color32, Label, Layout, RichText, TextEdit, Ui};
use std::path::Path;

impl Manager {
    pub(super) fn browser(&mut self, ui: &mut Ui, root: &Path) {
        ui.horizontal(|ui| {
            ui.add_sized(
                [ui.available_width() - 192.0, 36.0],
                Label::new(RichText::new(instance::name(root)).size(24.0).strong()).truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("移出列表").clicked() {
                    self.forget();
                }
                if ui.button("实例目录").clicked() {
                    self.reveal(root);
                }
            });
        });
        if self.roots().get(self.selected).map(|p| p.as_path()) != Some(root) {
            return;
        }
        let path = root.display().to_string();
        ui.add(Label::new(RichText::new(&path).color(theme::MUTED)).truncate())
            .on_hover_text(path);
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.backup.is_none(), theme::primary("维基助手"))
                .clicked()
            {
                self.center = Some(super::center::Hub::open(root));
            }
            if ui
                .add_enabled(self.backup.is_none(), theme::primary("更新整合包"))
                .clicked()
            {
                self.wizard = Some(super::wizard::Wizard::new(root));
            }
            for section in Section::ALL {
                let active = self.section == section;
                let color = if active { Color32::WHITE } else { theme::INK };
                let label = RichText::new(section.title()).color(color);
                if ui.selectable_label(active, label).clicked() {
                    self.select(self.selected, section);
                }
            }
        });
        ui.separator();
        self.toolbar(ui, root);
        self.list(ui);
    }

    fn toolbar(&mut self, ui: &mut Ui, root: &Path) {
        let dir = root.join(self.section.folder());
        ui.horizontal(|ui| {
            ui.add(
                TextEdit::singleline(&mut self.search)
                    .hint_text("搜索名称")
                    .desired_width(140.0),
            );
            if ui.button("刷新").clicked() {
                self.refresh();
            }
            if ui.button("打开目录").clicked() {
                self.reveal(&dir);
            }
            if self.section == Section::Config
                && ui
                    .add_enabled(self.backup.is_none(), theme::primary("备份配置"))
                    .clicked()
            {
                self.start_backup(&dir);
            }
        });
    }
}
