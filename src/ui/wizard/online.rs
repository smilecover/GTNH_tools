use super::theme;
#[cfg(test)]
mod tests;
use crate::update::{
    Mode, Request,
    download::{self, Pack, Source},
    version,
};
use eframe::egui::{ComboBox, Ui};
use std::{
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Default)]
pub(super) struct Online {
    pub manual: bool,
    source: Source,
    packs: Vec<Pack>,
    selected: Option<usize>,
    preferred: Option<(String, String)>,
    task: Option<JoinHandle<anyhow::Result<Vec<Pack>>>>,
    failed: bool,
}

impl Online {
    pub fn selected(&self) -> Option<&Pack> {
        self.packs.get(self.selected?)
    }

    pub fn reset_choice(&mut self, req: &mut Request) {
        if !self.manual {
            self.preferred = None;
            self.selected = download::recommended(&self.packs, &req.from);
            req.package.clear();
            req.to.clear();
        }
    }

    fn reload(&mut self, req: &mut Request, error: &mut String) {
        let source = self.source;
        let server = req.mode == Mode::Server;
        self.packs.clear();
        self.failed = false;
        self.selected = None;
        req.package.clear();
        req.to.clear();
        error.clear();
        self.task = Some(thread::spawn(move || source.list(server)));
    }

    pub fn show(&mut self, ui: &mut Ui, req: &mut Request, error: &mut String) {
        ui.horizontal_wrapped(|ui| {
            let before = self.source;
            for source in [Source::Official, Source::Mirror] {
                ui.radio_value(&mut self.source, source, source.label());
            }
            let refresh = ui.button("刷新版本").clicked();
            if refresh
                || before != self.source
                || (self.packs.is_empty() && self.task.is_none() && !self.failed)
            {
                self.reload(req, error);
            }
            ui.hyperlink_to("官网", "https://www.gtnewhorizons.com/downloads/");
            ui.hyperlink_to("镜像站", "https://mirror.gaytnh.com/");
        });
        if let Some(task) = &self.task {
            if !task.is_finished() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("正在获取正式版列表，速度慢时可以切换下载站。");
                });
                ui.ctx().request_repaint_after(Duration::from_millis(120));
                return;
            }
            match self
                .task
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("查询中断")))
            {
                Ok(packs) => {
                    self.packs = packs;
                    self.selected = match &self.preferred {
                        Some((version, java)) => self
                            .packs
                            .iter()
                            .position(|p| &p.version == version && &p.java == java),
                        None => download::recommended(&self.packs, &req.from),
                    };
                }
                Err(e) => {
                    self.failed = true;
                    *error = format!("{e}，请切换下载站或刷新。");
                }
            }
            ui.ctx().request_repaint();
        }
        if self.packs.is_empty() {
            return;
        }
        let previous = self.selected;
        let best = download::recommended(&self.packs, &req.from);
        let title = self
            .selected()
            .map(Pack::label)
            .unwrap_or_else(|| "选择目标版本".into());
        ComboBox::from_id_salt("gtnh_pack")
            .width(280.)
            .selected_text(title)
            .show_ui(ui, |ui| {
                for (i, p) in self.packs.iter().enumerate() {
                    let mut label = p.label();
                    if Some(i) == best {
                        label.push_str("   推荐");
                    }
                    ui.selectable_value(&mut self.selected, Some(i), label);
                }
            });
        if self.selected != previous {
            self.preferred = self.selected().map(|p| (p.version.clone(), p.java.clone()));
            req.package.clear();
            error.clear();
        }
        if let Some(pack) = self.selected() {
            req.to = pack.version.clone();
            if let Err(e) = version::check(&req.from, &req.to) {
                ui.colored_label(theme::RED, e.to_string());
            } else if req.package.is_file() {
                ui.colored_label(theme::TEAL, format!("已下载    {}", req.package.display()));
            }
        } else if let Some((version, java)) = &self.preferred {
            ui.label(format!(
                "此站没有 GTNH {version} 的 Java {java} 包，请重新选择或换站。"
            ));
        } else if req.from.trim().is_empty() {
            ui.label("填入当前版本后会自动推荐下一步可升级的版本。");
        } else {
            ui.label("没有可直接升级的正式版，请核对当前版本，或切换下载站。");
        }
        ui.label("请按启动器或服务端实际使用的 Java 版本选择。联机请与服主核对版本。");
        ui.colored_label(
            theme::MUTED,
            "自动检测分片支持，最多使用 6 个线程。下载站不支持时自动切换为单连接。",
        );
    }
}
