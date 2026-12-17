use super::{Hub, theme};
use crate::{addons, wiki::Item};
use eframe::egui::{Button, Ui};

impl Hub {
    pub(super) fn managed(&mut self, ui: &mut Ui) {
        ui.heading("由维基助手安装的项目");
        ui.label("每次进入时检查作者发布的更新。自动更新只跟随已选项目的同系列文件，存在多个候选时暂停。");
        ui.label(
            "模组重启游戏后加载。资源包需要在游戏的「选项 → 资源包」中启用，更新后请重新确认。",
        );
        if self.records.is_empty() {
            ui.label("没有可跟踪的在线安装记录。本地导入的文件由你手动管理。");
        } else if ui
            .add_enabled(self.job.is_none(), theme::primary("检查并更新订阅"))
            .clicked()
        {
            self.check_updates();
        }
        for i in 0..self.records.len() {
            ui.separator();
            let asset = self.records[i].asset.clone();
            ui.label(format!("{}    {}", asset.name, asset.version));
            ui.label(&asset.filename);
            ui.horizontal_wrapped(|ui| {
                let mut auto = self.records[i].automatic;
                if ui
                    .add_enabled(
                        self.job.is_none() && !asset.digest.is_empty(),
                        eframe::egui::Checkbox::new(&mut auto, "自动更新"),
                    )
                    .changed()
                {
                    self.records[i].automatic = auto;
                    if let Err(e) = addons::save(&self.root, &self.records) {
                        self.records[i].automatic = !auto;
                        self.error = e.to_string();
                    }
                }
                if ui
                    .add_enabled(self.job.is_none(), Button::new("查看发布文件"))
                    .clicked()
                {
                    self.lookup(
                        asset.kind,
                        Item {
                            name: asset.name,
                            link: asset.project,
                            details: String::new(),
                        },
                    );
                }
            });
        }
        ui.separator();
        for message in &self.messages {
            ui.label(message);
        }
    }
}
