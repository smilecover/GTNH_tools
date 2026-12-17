use super::{Manager, theme};
use crate::instance::Section;
use eframe::egui::{Align, Color32, Frame, Label, Layout, ScrollArea, Ui, vec2};
use std::path::Path;

impl Manager {
    pub(super) fn list(&mut self, ui: &mut Ui) {
        let query = self.search.trim().to_lowercase();
        let matches: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, path)| {
                let name = path.file_name()?.to_string_lossy();
                (query.is_empty() || name.to_lowercase().contains(&query)).then_some(index)
            })
            .collect();

        if matches.is_empty() {
            let hint = match self.section {
                _ if !query.is_empty() => "没有匹配的名称",
                Section::Saves => "没有找到包含 level.dat 的世界存档",
                Section::Config => "config 目录中暂无配置",
                Section::Mods => "mods 目录中暂无内容",
            };
            ui.add_space(30.0);
            ui.vertical_centered(|ui| ui.colored_label(theme::MUTED, hint));
            return;
        }

        ui.colored_label(
            theme::MUTED,
            format!("{}  /  {} 项", self.section.folder(), matches.len()),
        );
        ScrollArea::vertical()
            .id_salt((self.selected, self.section, query))
            .show_rows(ui, 48.0, matches.len(), |ui, rows| {
                for index in rows {
                    let path = self.entries[matches[index]].clone();
                    self.row(ui, &path);
                }
            });
    }

    fn row(&mut self, ui: &mut Ui, path: &Path) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        Frame::none()
            .fill(Color32::WHITE)
            .rounding(6.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                let size = vec2(ui.available_width(), 32.0);
                ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                    if self.section == Section::Saves
                        && ui
                            .add_enabled(self.backup.is_none(), theme::primary("备份存档"))
                            .clicked()
                    {
                        self.start_backup(path);
                    }
                    let action = if path.is_dir() {
                        "打开目录"
                    } else {
                        "所在目录"
                    };
                    if ui.button(action).clicked() {
                        self.reveal(path);
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(Label::new(name.as_ref()).truncate())
                            .on_hover_text(path.display().to_string());
                    });
                });
            });
    }
}
