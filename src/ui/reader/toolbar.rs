use super::{Reader, Shelf, theme};
use crate::wiki::{TOPICS, reading};
use eframe::egui::{self, Ui};

impl Reader {
    pub(super) fn toggle_shelf(&mut self) {
        let online = self.shelf.is_some();
        if let Some(browser) = &self.browser {
            let _ = browser.view.focus_parent();
            if let Err(e) = browser.view.set_visible(online) {
                self.notice = e.to_string();
                self.browser = None;
            }
        }
        self.shelf = (!online).then(Shelf::load);
    }

    pub(super) fn toolbar(&mut self, ui: &mut Ui) -> bool {
        let mut exit = false;
        ui.horizontal_wrapped(|ui| {
            exit = ui.add(theme::primary("返回工具")).clicked();
            ui.heading("中文维基");
            let mode = if self.shelf.is_some() {
                "在线阅读"
            } else {
                "离线阅读"
            };
            if ui.button(mode).clicked() {
                self.toggle_shelf();
            }
            if self.shelf.is_none() {
                self.controls(ui);
            }
            ui.hyperlink_to("浏览器打开", &self.address);
        });
        if self.shelf.is_none() {
            ui.horizontal_wrapped(|ui| {
                let input = ui.add_sized(
                    [220., 32.],
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("输入关键词或中文维基链接"),
                );
                if input.clicked()
                    && let Some(browser) = &self.browser
                {
                    let _ = browser.view.focus_parent();
                }
                if (input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                    || ui.add(theme::primary("搜索")).clicked()
                {
                    match reading::search(&self.query) {
                        Ok(url) => self.navigate(url),
                        Err(e) => self.notice = e.to_string(),
                    }
                }
                for (index, label) in [
                    (5, "首页"),
                    (3, "安装更新"),
                    (0, "模组"),
                    (1, "资源包"),
                    (2, "配置"),
                    (4, "开服"),
                    (6, "ServerUtilities"),
                ] {
                    if ui.link(label).clicked() {
                        self.navigate(TOPICS[index].chinese());
                    }
                }
            });
        }
        if let Some(url) = self.external.clone() {
            ui.horizontal_wrapped(|ui| {
                ui.label("站外链接");
                ui.hyperlink_to("用浏览器打开", url.as_str())
                    .on_hover_text(url.as_str());
                if ui.button("忽略").clicked() {
                    self.external = None;
                }
                ui.label(url.domain().unwrap_or_default());
            });
        }
        if !self.notice.is_empty() {
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("关闭提示").clicked() {
                    self.notice.clear();
                }
                ui.label(&self.notice);
            });
        }
        exit
    }

    fn controls(&mut self, ui: &mut Ui) {
        let action = if ui.button("后退").clicked() {
            Some("history.back()")
        } else if ui.button("前进").clicked() {
            Some("history.forward()")
        } else {
            None
        };
        let refresh = ui.button("刷新").clicked();
        let save = ui
            .button("保存此页")
            .on_hover_text("保存正文，供离线阅读")
            .clicked();
        let Some(browser) = &self.browser else { return };
        let result = if let Some(js) = action {
            browser.view.evaluate_script(js)
        } else if refresh {
            browser.view.reload()
        } else if save {
            self.notice = "正在读取正文…".into();
            browser.save()
        } else {
            return;
        };
        if let Err(e) = result {
            self.notice = e.to_string();
        }
    }
}
