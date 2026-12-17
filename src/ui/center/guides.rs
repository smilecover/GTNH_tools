use super::{Hub, theme};
use crate::{
    settings,
    wiki::{self, TOPICS},
};
use eframe::egui::{self, ScrollArea, Ui};

impl Hub {
    pub(super) fn source(&self, ui: &mut Ui, index: usize) {
        let page = &self.catalog.pages[index];
        ui.horizontal_wrapped(|ui| {
            ui.hyperlink_to("中文原文", TOPICS[index].chinese());
            if page.source.contains("gtnewhorizons.com") {
                ui.hyperlink_to("英文维基备用来源", &page.source);
            } else if page.source.contains("huijiwiki.com") {
                ui.label("中文维基同步");
            } else if !page.source.is_empty() {
                ui.label("浏览器导入");
            }
            if page.updated > 0 {
                ui.colored_label(
                    theme::MUTED,
                    format!(
                        "{} 分钟前保存",
                        wiki::now().saturating_sub(page.updated) / 60
                    ),
                );
            } else {
                ui.label("尚无在线缓存");
            }
        });
    }

    pub(super) fn guides(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (index, topic) in TOPICS.iter().enumerate() {
                if ui
                    .selectable_label(self.topic == index, topic.title)
                    .clicked()
                {
                    self.topic = index;
                    self.query.clear();
                }
            }
        });
        if self.topic >= TOPICS.len() {
            self.extra_page(ui);
            return;
        }
        if ui.button("订阅其他维基页面").clicked() {
            self.topic = TOPICS.len();
            self.query.clear();
            return;
        }
        self.source(ui, self.topic);
        ui.label("每 12 小时检查一次。需手动导入时，点击「中文原文 → 浏览器打开」，在浏览器中将网页另存为 HTML。");
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.refresh.is_none(), egui::Button::new("导入本页 HTML"))
                .clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("HTML", &["html", "htm"])
                    .pick_file()
            {
                match wiki::import(self.topic, &path) {
                    Ok(page) => {
                        self.catalog.pages[self.topic] = page;
                        self.switches = settings::list(&self.root, &self.catalog.pages[2]);
                        self.error.clear();
                    }
                    Err(e) => self.error = format!("{e:#}"),
                }
            }
            ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("搜索当前指南"));
        });
        let q = self.query.trim().to_lowercase();
        ScrollArea::vertical()
            .id_salt(("guide", self.topic, &q))
            .show(ui, |ui| {
                for notice in &self.catalog.notices {
                    ui.colored_label(theme::RED, notice);
                }
                for text in &self.catalog.pages[self.topic].lines {
                    if q.is_empty() || text.to_lowercase().contains(&q) {
                        ui.label(text);
                    }
                }
            });
    }
}
