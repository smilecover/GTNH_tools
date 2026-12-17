use super::{Manager, Reader, reading};
use eframe::egui::{Context, ViewportCommand};

impl eframe::App for Manager {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if let Some(reader) = &mut self.reader {
            let close = ctx.input(|i| i.viewport().close_requested())
                && (self.center.is_some() || self.wizard.is_some() || self.backup.is_some());
            if close {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            if close || !reader.show(ctx, frame) {
                self.reader = None;
                ctx.send_viewport_cmd(ViewportCommand::Title("GTNH Tools · 整合包管理".into()));
                ctx.request_repaint();
            }
            return;
        }
        self.show(ctx);
        let link = ctx.output_mut(|out| {
            if reading::internal(&out.open_url.as_ref()?.url) {
                out.open_url.take()
            } else {
                None
            }
        });
        if let Some(link) = link {
            self.reader = Some(Reader::new(link.url));
            ctx.request_repaint();
        }
    }
}
