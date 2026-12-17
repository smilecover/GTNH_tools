#[cfg(all(windows, test))]
mod live;
mod native;
mod offline;
mod route;
#[cfg(test)]
mod tests;
mod toolbar;

use super::{Manager, theme};
use crate::wiki::{
    reading::{self, HOME},
    web,
};
use eframe::egui::{self, Context, ViewportCommand};
use native::{Browser, Event};
use offline::Shelf;

pub(super) struct Reader {
    browser: Option<Browser>,
    address: String,
    query: String,
    notice: String,
    external: Option<url::Url>,
    shelf: Option<Shelf>,
}

impl Reader {
    pub fn home() -> Self {
        Self::new(HOME.into())
    }

    fn new(address: String) -> Self {
        Self {
            browser: None,
            address,
            query: String::new(),
            notice: String::new(),
            external: None,
            shelf: None,
        }
    }

    fn navigate(&mut self, url: String) {
        let Some(link) = web::url(&url) else { return };
        if !reading::internal(link.as_str()) {
            self.external = Some(link);
            return;
        }
        self.address = link.into();
        self.notice.clear();
        self.external = None;
        if let Some(browser) = &self.browser
            && let Err(e) = browser.view.load_url(&self.address)
        {
            self.notice = e.to_string();
        }
    }

    fn events(&mut self, ctx: &Context) {
        let Some(browser) = &self.browser else { return };
        native::poll(ctx);
        let events: Vec<_> = browser.events.try_iter().collect();
        if let Ok(url) = browser.view.url()
            && reading::internal(&url)
        {
            self.address = url;
        }
        for event in events {
            match event {
                Event::Link(url) => self.navigate(url),
                Event::Title(title) => ctx.send_viewport_cmd(ViewportCommand::Title(format!(
                    "GTNH Tools · 中文维基 · {}",
                    title.chars().take(80).collect::<String>()
                ))),
                Event::Saved(json) => {
                    self.notice = match reading::save(&json) {
                        Ok(_) => {
                            if self.shelf.is_some() {
                                self.shelf = Some(Shelf::load());
                            }
                            "已保存正文，可在「离线阅读」中查找".into()
                        }
                        Err(e) => e.to_string(),
                    };
                }
            }
        }
    }

    fn show(&mut self, ctx: &Context, frame: &eframe::Frame) -> bool {
        self.events(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::PAPER).inner_margin(12.0))
            .show(ctx, |ui| {
                if self.toolbar(ui) {
                    return false;
                }
                ui.separator();
                if let Some(shelf) = &mut self.shelf {
                    if let Some(link) = shelf.show(ui) {
                        self.toggle_shelf();
                        self.navigate(link);
                    }
                    return true;
                }
                let bounds = native::bounds(ui);
                let result = match self.browser.as_mut() {
                    Some(browser) => browser.resize(bounds),
                    None => Browser::open(frame, &self.address, bounds).map(|browser| {
                        self.browser = Some(browser);
                        ctx.request_repaint();
                    }),
                };
                if let Err(e) = result {
                    self.browser = None;
                    self.notice = format!("无法启动内置网页，可用离线阅读或外部浏览器。{e}");
                    self.toggle_shelf();
                    ctx.request_repaint();
                }
                true
            })
            .inner
    }
}
