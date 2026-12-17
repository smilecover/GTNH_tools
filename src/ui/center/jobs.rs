use super::Hub;
use crate::{
    addons::{self, Asset},
    settings, wiki,
};
use eframe::egui::{Context, ViewportCommand};
use rfd::{MessageButtons, MessageDialog, MessageDialogResult};
use std::{
    thread,
    time::{Duration, Instant},
};

pub(super) enum Output {
    Files(Vec<Asset>),
    Report(Vec<String>),
}

pub(super) fn confirm(title: &str, description: &str) -> bool {
    MessageDialog::new()
        .set_title(title)
        .set_description(description)
        .set_buttons(MessageButtons::OkCancel)
        .show()
        == MessageDialogResult::Ok
}

impl Hub {
    pub(super) fn sync(&mut self, force: bool) {
        self.next_sync = Instant::now() + Duration::from_secs(43200);
        self.refresh = Some(thread::spawn(move || wiki::refresh(force)));
    }

    pub(super) fn check_updates(&mut self) {
        self.pending_check = false;
        let allow = self.records.iter().any(|r| r.automatic)
            && confirm(
                "已开启自动更新",
                "请先退出游戏。确定后自动更新已订阅的项目，取消仅检查新版本。",
            );
        let root = self.root.clone();
        self.job = Some(thread::spawn(move || {
            addons::check(&root, allow).map(Output::Report)
        }));
    }

    pub(super) fn poll(&mut self, ctx: &Context) {
        if self.refresh.is_none() && Instant::now() >= self.next_sync {
            self.sync(false);
        }
        if self.refresh.as_ref().is_some_and(|w| w.is_finished()) {
            if let Ok(data) = self.refresh.take().unwrap().join() {
                self.catalog = data;
                self.switches = settings::list(&self.root, &self.catalog.pages[2]);
            } else {
                self.error = "同步中断，继续使用缓存。".into();
            }
        }
        if self.job.as_ref().is_some_and(|w| w.is_finished()) {
            let result = self
                .job
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("任务中断")));
            match result {
                Ok(Output::Files(files)) => {
                    self.tab = if files[0].kind == wiki::Kind::Mod {
                        0
                    } else {
                        1
                    };
                    self.automatic = false;
                    self.files = files;
                    self.error.clear();
                }
                Ok(Output::Report(report)) => {
                    self.messages = report;
                    self.files.clear();
                    self.error.clear();
                    self.reload();
                }
                Err(e) => self.error = format!("{e:#}。可打开项目页查看作者说明。"),
            }
        }
        if self.job.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        if self.pending_check
            && self.refresh.is_none()
            && self.job.is_none()
            && self.files.is_empty()
        {
            self.check_updates();
        }
        if self.job.is_some() || self.refresh.is_some() {
            ctx.request_repaint_after(Duration::from_millis(180));
        } else {
            ctx.request_repaint_after(self.next_sync.saturating_duration_since(Instant::now()));
        }
    }
}
