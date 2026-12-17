mod fields;
mod sections;

use super::{Hub, jobs::confirm, theme};
use crate::{
    settings::su::{Config, Source},
    wiki::SERVER_UTILITIES,
};
use eframe::egui::{ScrollArea, Ui};
use std::path::Path;

pub(super) struct Editor {
    config: Config,
    source: Option<Source>,
    group: String,
    message: String,
    error: String,
}

impl Hub {
    pub(super) fn server_utilities(&mut self, ui: &mut Ui) {
        self.source(ui, SERVER_UTILITIES);
        let editor = self.su.get_or_insert_with(|| Editor::new(&self.root));
        editor.show(ui, &self.root, self.job.is_none());
    }
}

impl Editor {
    fn new(root: &Path) -> Self {
        Self {
            config: Config::load(root),
            source: None,
            group: String::new(),
            message: String::new(),
            error: String::new(),
        }
    }

    pub(super) fn keep_editing(&self) -> bool {
        self.config.changed()
            && !confirm(
                "还有未保存的修改",
                "继续将放弃本次 ServerUtilities 修改。确定继续吗？",
            )
    }

    fn show(&mut self, ui: &mut Ui, root: &Path, idle: bool) {
        ui.horizontal_wrapped(|ui| {
            for (source, title) in [
                (None, "区块与传送"),
                (Some(Source::Ranks), "权限组额度"),
                (Some(Source::Main), "主配置"),
                (Some(Source::Client), "客户端"),
            ] {
                if source == Some(Source::Client) && root.join("server.properties").exists() {
                    continue;
                }
                if ui.selectable_label(self.source == source, title).clicked() {
                    self.source = source;
                    self.group.clear();
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let dirty = self.config.changed();
            if ui
                .add_enabled(dirty && idle, theme::primary("预览并保存"))
                .clicked()
            {
                self.save(root);
            }
            if ui.button("重新读取").clicked() && !self.keep_editing() {
                *self = Self::new(root);
            }
            if ui.button("打开配置目录").clicked() {
                let folder = root.join("serverutilities");
                if !folder.is_dir() {
                    self.error = "未找到 serverutilities，请先启动一次游戏。".into();
                } else if let Err(e) = super::super::actions::open_folder(&folder) {
                    self.error = e.to_string();
                }
            }
            if dirty {
                ui.colored_label(theme::TEAL, "有未保存的修改");
            }
        });
        ScrollArea::vertical()
            .id_salt(("su", self.source.map(|s| s.file())))
            .show(ui, |ui| {
                if !self.error.is_empty() {
                    ui.colored_label(theme::RED, &self.error);
                }
                if !self.message.is_empty() {
                    ui.colored_label(theme::TEAL, &self.message);
                }
                ui.label(
                    "单机修改当前实例。联机的区块、权限与传送由服主设置，客户端选项只影响本机。",
                );
                match self.source {
                    None => self.quick(ui),
                    Some(source) => self.section(ui, source),
                }
                for warning in &self.config.warnings {
                    ui.colored_label(theme::MUTED, warning);
                }
            });
    }

    fn save(&mut self, root: &Path) {
        self.message.clear();
        self.error.clear();
        let preview = match self.config.preview() {
            Ok(text) => text,
            Err(e) => {
                self.error = e.to_string();
                return;
            }
        };
        let summary =
            format!("请先退出游戏或停止服务端。保存前会自动备份，重启后生效。\n\n{preview}");
        if !confirm("确认修改 ServerUtilities", &summary) {
            return;
        }
        match self.config.save(root) {
            Ok(path) => {
                self.message = format!("保存成功，请重启游戏或服务端。备份位于 {}", path.display());
                self.config = Config::load(root);
            }
            Err(e) => self.error = format!("{e:#}"),
        }
    }
}
