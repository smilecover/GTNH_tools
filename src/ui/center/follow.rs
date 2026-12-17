use super::{Hub, theme};
use crate::wiki::{TOPICS, follow};
use eframe::egui::{self, ScrollArea, Ui};

impl Hub {
    pub(super) fn extra_page(&mut self, ui: &mut Ui) {
        ui.label("粘贴 GTNH 中文或英文维基的文章链接。订阅后会自动刷新正文。");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.article)
                    .desired_width(390.0)
                    .hint_text("https://gtnh.huijiwiki.com/wiki/…"),
            );
            if ui
                .add_enabled(self.refresh.is_none(), theme::primary("订阅"))
                .clicked()
            {
                match follow::add(&self.article) {
                    Ok(list) => {
                        self.topic = TOPICS.len() + list.len() - 1;
                        self.catalog.extra = list;
                        self.error.clear();
                        self.article.clear();
                        self.sync(false);
                    }
                    Err(e) => self.error = e.to_string(),
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (index, guide) in self.catalog.extra.iter().enumerate() {
                let label = guide
                    .page
                    .lines
                    .first()
                    .map(|s| s.chars().take(14).collect::<String>())
                    .unwrap_or_else(|| format!("文章 {}", index + 1));
                if ui.button(label).on_hover_text(&guide.url).clicked() {
                    self.topic = TOPICS.len() + index;
                }
            }
        });
        let index = self.topic - TOPICS.len();
        let Some(guide) = self.catalog.extra.get(index) else {
            return;
        };
        ui.hyperlink_to("查看原页面", &guide.url);
        if ui
            .add_enabled(self.refresh.is_none(), egui::Button::new("取消此订阅"))
            .clicked()
        {
            self.catalog.extra.remove(index);
            if let Err(e) = follow::save(&self.catalog.extra) {
                self.error = e.to_string();
            }
            self.topic = TOPICS.len();
            return;
        }
        ScrollArea::vertical().id_salt(&guide.url).show(ui, |ui| {
            for line in &self.catalog.notices {
                ui.colored_label(theme::RED, line);
            }
            for text in &guide.page.lines {
                ui.label(text);
            }
        });
    }
}
