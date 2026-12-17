use crate::{library, wiki::reading};
use anyhow::Result;
use eframe::egui;
use std::sync::mpsc::{self, Receiver, Sender};
use wry::{
    WebContext, WebView, WebViewBuilder,
    dpi::{PhysicalPosition, PhysicalSize},
};

pub(super) enum Event {
    Link(String),
    Title(String),
    Saved(String),
}

pub(super) struct Browser {
    pub view: WebView,
    pub events: Receiver<Event>,
    sender: Sender<Event>,
    bounds: [i32; 4],
    _context: WebContext,
}

fn rect([x, y, w, h]: [i32; 4]) -> wry::Rect {
    wry::Rect {
        position: PhysicalPosition::new(x, y).into(),
        size: PhysicalSize::new(w.max(1) as u32, h.max(1) as u32).into(),
    }
}

impl Browser {
    pub fn open(frame: &eframe::Frame, url: &str, bounds: [i32; 4]) -> Result<Self> {
        #[cfg(target_os = "linux")]
        if !gtk::is_initialized() {
            // wry 的子窗口和 eframe 需要使用同一个 X11 显示。
            gtk::gdk::set_allowed_backends("x11");
            gtk::init()?;
        }
        let path = library::settings_file()?.with_file_name("webview");
        std::fs::create_dir_all(&path)?;
        let mut context = WebContext::new(Some(path));
        let (sender, events) = mpsc::channel();
        let navigation = sender.clone();
        let popup = sender.clone();
        let title = sender.clone();
        let view = WebViewBuilder::new_with_web_context(&mut context)
            .with_bounds(rect(bounds))
            .with_focused(false)
            .with_navigation_handler(move |url| {
                if reading::internal(&url) || url == "about:blank" {
                    return true;
                }
                let _ = navigation.send(Event::Link(url));
                false
            })
            .with_new_window_req_handler(move |url, _| {
                let _ = popup.send(Event::Link(url));
                wry::NewWindowResponse::Deny
            })
            .with_download_started_handler(|_, _| false)
            .with_document_title_changed_handler(move |name| {
                let _ = title.send(Event::Title(name));
            })
            .with_url(url::Url::parse(url)?.as_str())
            .build_as_child(frame)?;
        Ok(Self {
            view,
            events,
            sender,
            bounds,
            _context: context,
        })
    }

    pub fn resize(&mut self, bounds: [i32; 4]) -> Result<()> {
        if self.bounds != bounds {
            self.view.set_bounds(rect(bounds))?;
            self.bounds = bounds;
        }
        Ok(())
    }

    pub fn save(&self) -> wry::Result<()> {
        let sender = self.sender.clone();
        self.view.evaluate_script_with_callback(
            r#"({
                title: document.querySelector('#firstHeading, .mw-first-heading, h1')?.innerText.trim().split('\n')[0] || document.title,
                url: location.href,
                text: document.querySelector('.mw-parser-output, #mw-content-text, article')?.innerText || ''
            })"#,
            move |data| { let _ = sender.send(Event::Saved(data)); },
        )
    }
}

pub(super) fn bounds(ui: &egui::Ui) -> [i32; 4] {
    let r = ui.available_rect_before_wrap();
    [r.left(), r.top(), r.width(), r.height()]
        .map(|n| (n * ui.ctx().pixels_per_point()).round() as i32)
}

pub(super) fn poll(ctx: &egui::Context) {
    #[cfg(target_os = "linux")]
    {
        for _ in 0..64 {
            if !gtk::events_pending() {
                break;
            }
            gtk::main_iteration_do(false);
        }
    }
    let delay = if cfg!(target_os = "linux") { 16 } else { 180 };
    ctx.request_repaint_after(std::time::Duration::from_millis(delay));
}
