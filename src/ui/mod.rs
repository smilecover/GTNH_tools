mod actions;
mod browser;
mod center;
mod file_list;
mod reader;
mod sidebar;
mod theme;
mod welcome;
mod wizard;

use crate::instance::Section;
use crate::library::{Library, settings_file};
use eframe::egui::{self, Context, Frame, RichText};
use std::{io, path::PathBuf, thread::JoinHandle};

pub struct Manager {
    library: io::Result<Library>,
    selected: usize,
    section: Section,
    entries: Vec<PathBuf>,
    search: String,
    status: Result<String, String>,
    backup: Option<JoinHandle<io::Result<PathBuf>>>,
    wizard: Option<wizard::Wizard>,
    center: Option<center::Hub>,
    reader: Option<reader::Reader>,
}

impl Manager {
    pub fn new(ctx: &Context) -> Self {
        let mut app = Self::with_library(ctx, settings_file().and_then(Library::load));
        if std::env::args_os().skip(1).any(|arg| arg == "--wiki") {
            app.reader = Some(reader::Reader::home());
        }
        app
    }

    fn with_library(ctx: &Context, library: io::Result<Library>) -> Self {
        theme::install(ctx);
        let mut app = Self {
            library,
            selected: 0,
            section: Section::default(),
            entries: Vec::new(),
            search: String::new(),
            status: Ok("本地管理  /  实例列表自动保存".into()),
            backup: None,
            wizard: None,
            center: None,
            reader: None,
        };
        app.refresh();
        app
    }

    fn roots(&self) -> &[PathBuf] {
        self.library.as_ref().map_or(&[], Library::roots)
    }

    fn select(&mut self, index: usize, section: Section) {
        self.selected = index;
        self.section = section;
        self.search.clear();
        self.refresh();
    }

    fn refresh(&mut self) {
        self.entries.clear();
        if let Some(root) = self.roots().get(self.selected) {
            match self.section.entries(root) {
                Ok(entries) => {
                    self.entries = entries;
                    self.status = Ok("请先退出游戏，再备份存档或配置。".into());
                }
                Err(e) => self.status = Err(e.to_string()),
            }
        }
    }

    fn footer(&self, ctx: &Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(Frame::none().fill(theme::PAPER).inner_margin(12.0))
            .show(ctx, |ui| {
                if self.backup.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("正在复制文件，备份完成前请保持窗口打开。");
                    });
                } else {
                    let (text, color) = match &self.status {
                        Ok(s) => (s, theme::TEAL),
                        Err(s) => (s, theme::RED),
                    };
                    ui.label(RichText::new(text).size(14.0).color(color));
                }
            });
    }

    fn show(&mut self, ctx: &Context) {
        if let Some(center) = &mut self.center {
            if !center.show(ctx) {
                self.center = None;
                self.refresh();
            }
            return;
        }
        if self.wizard.is_some() {
            self.show_wizard(ctx);
            return;
        }
        self.poll_backup(ctx);
        self.sidebar(ctx);
        self.footer(ctx);
        egui::CentralPanel::default()
            .frame(Frame::none().fill(theme::PAPER).inner_margin(28.0))
            .show(ctx, |ui| {
                if let Err(error) = &self.library {
                    ui.heading("无法读取实例列表");
                    ui.label(error.to_string());
                    if let Ok(path) = settings_file() {
                        ui.label(path.display().to_string());
                    }
                    ui.label("请检查文件内容和权限后重新启动。原列表已保留。");
                } else if let Some(root) = self.roots().get(self.selected).cloned() {
                    self.browser(ui, &root);
                } else {
                    self.welcome(ui);
                }
            });
    }
}

#[cfg(test)]
mod tests;
