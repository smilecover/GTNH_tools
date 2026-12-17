use super::{Editor, fields, theme};
use crate::settings::su::{self, Source};
use eframe::egui::{ComboBox, Ui};

impl Editor {
    pub(super) fn quick(&mut self, ui: &mut Ui) {
        if self.config.doc(Source::Main).is_none() {
            ui.label("未读取到 SU 主配置，请确认选择的是包含 serverutilities 文件夹的游戏目录。");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let ready = self.config.enabled("world", "chunk_claiming")
                && self.config.enabled("world", "chunk_loading");
            if ui.button("同时开启认领和加载").clicked() {
                match self.config.loading() {
                    Ok(()) => self.error.clear(),
                    Err(e) => self.error = e.to_string(),
                }
            }
            ui.label(if ready {
                "区块加载条件已满足"
            } else {
                "需要同时开启以下两项"
            });
        });
        for (section, key) in [
            ("world", "chunk_claiming"),
            ("world", "chunk_loading"),
            ("commands", "home"),
            ("ranks", "enabled"),
            ("commands", "tpa"),
            ("commands", "back"),
            ("commands", "rtp"),
            ("commands", "spawn"),
            ("commands", "warp"),
            ("backups", "enable_backups"),
        ] {
            self.single(ui, section, key);
        }
        ui.separator();
        ui.label("在物品栏左侧打开地图。左键认领，Shift + 左键加载，Shift + 右键停止加载。");
        ui.label("开启 Home 后可用 /sethome 家名、/home 家名、/delhome 家名。修改数量和冷却请进入「权限组额度」。");
    }

    fn single(&mut self, ui: &mut Ui, group: &str, key: &str) {
        if let Some(field) = self
            .config
            .fields(Source::Main)
            .iter_mut()
            .find(|f| f.group == group && f.key == key)
        {
            fields::row(ui, field);
        }
    }

    pub(super) fn section(&mut self, ui: &mut Ui, source: Source) {
        ui.small(source.file());
        if source == Source::Ranks {
            ui.label(
                "编辑额度需开启权限组机制。单人开启作弊时请检查 admin，普通玩家通常使用 player。",
            );
            self.single(ui, "ranks", "enabled");
        }
        let Some(doc) = self.config.doc(source) else {
            return;
        };
        let groups = doc.groups();
        if !groups.contains(&self.group) {
            self.group = groups.first().cloned().unwrap_or_default();
        }
        let title = |name: &str| {
            if source == Source::Ranks {
                name.to_string()
            } else {
                format!("{}  ·  {}", su::group(name), name)
            }
        };
        ComboBox::from_id_salt("su_group")
            .selected_text(title(&self.group))
            .show_ui(ui, |ui| {
                for name in groups {
                    ui.selectable_value(&mut self.group, name.clone(), title(&name));
                }
            });
        if source == Source::Ranks {
            ui.label("额度范围为 0 至 30000。等待与冷却可填 0s 或 5s。修改默认组和优先级会影响权限分配。");
            if doc.get(&self.group, "serverutilities.claims.bypass_limits") == Some("true") {
                ui.colored_label(
                    theme::RED,
                    "该组会绕过认领限制。若要限制额度，请核对下方开关。",
                );
            }
        } else if self.group == "backups" {
            ui.label("间隔示例为 30m。保留策略可能覆盖份数限制，缩小上限可能导致游戏清理旧备份。");
        } else if self.group == "world" {
            ui.label("TRUE 强制开启，FALSE 强制关闭，DEFAULT 沿用默认规则。");
        }
        for field in self
            .config
            .fields(source)
            .iter_mut()
            .filter(|f| f.group == self.group)
        {
            fields::row(ui, field);
        }
    }
}
