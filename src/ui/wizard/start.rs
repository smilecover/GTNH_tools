use super::{Wizard, defaults, theme};
use crate::update::Mode;
use eframe::egui::Ui;

impl Wizard {
    pub(super) fn start(&mut self, ui: &mut Ui) {
        ui.heading("你平时怎么玩？");
        ui.label(format!("已选中    {}", self.request.old.display()));
        let mut mode = self.request.mode;
        ui.radio_value(
            &mut mode,
            Mode::Local,
            "单机玩家    保留自己的世界、地图、快捷键等数据",
        );
        ui.radio_value(
            &mut mode,
            Mode::Online,
            "联机玩家    世界在别人的服务器，只带走本机地图和设置",
        );
        ui.radio_value(
            &mut mode,
            Mode::Server,
            "服务器管理员    迁移本机服务端的世界、玩家信息和权限",
        );
        if mode != self.request.mode {
            self.request.mode = mode;
            self.online = Default::default();
            self.request.selected = defaults(mode);
            self.request.clone_old = false;
            self.request.package.clear();
            self.request.to.clear();
        }
        ui.separator();
        ui.heading("如何更新？");
        ui.radio_value(
            &mut self.request.clone_old,
            false,
            "迁移到新版（推荐）    保留新版模组和配置，按清单带走个人数据",
        );
        if mode != Mode::Online {
            ui.radio_value(
                &mut self.request.clone_old,
                true,
                "复制旧版再更新（高级）    保留旧目录的其他内容，替换整合包文件",
            );
        }
        ui.colored_label(
            theme::TEAL,
            "已使用当前实例。下一步将自动查询正式版，更新前会完整备份，保留旧实例。",
        );
        ui.label(
            "一次只升一个大版本。例如从 2.7 升到 2.9，先装 2.8，打开每个世界保存退出，再升到 2.9。",
        );
    }
}
