use super::{Hub, jobs::confirm, theme};
use crate::settings;
use eframe::egui::{self, Ui};

impl Hub {
    pub(super) fn config(&mut self, ui: &mut Ui) {
        if ui
            .add(theme::primary("ServerUtilities · 区块加载、Home 和权限组"))
            .clicked()
        {
            self.tab = 5;
        }
        self.source(ui, 2);
        ui.heading("格雷科技与维基配置");
        ui.label("只想看清画面时，关闭雾和粒子即可。关闭污染机制可能影响已有污染消散及相关机器。联机玩法由服务端决定。");
        ui.label(
            "仅修改已有开关并保留原文件备份。找不到配置时，请先启动一次对应实例，再退出并刷新。",
        );
        if !self.config_status.is_empty() {
            ui.colored_label(theme::TEAL, &self.config_status);
        }
        let mut refresh = ui.button("重新读取配置").clicked();
        for switch in &self.switches {
            ui.separator();
            ui.horizontal_wrapped(|ui|{
                ui.strong(&switch.title);
                let Some(on)=switch.value else {
                    ui.colored_label(theme::MUTED,"未找到唯一匹配的配置项");
                    return;
                };
                ui.colored_label(theme::TEAL,if on {"已开启"} else {"已关闭"});
                let action=if on {"关闭"} else {"开启"};
                if ui.add_enabled(self.job.is_none(),egui::Button::new(action)).clicked() {
                    let description=format!(
                        "请先退出游戏或停止服务端。\n{}\nB:{} = {}  →  {}\n更新前会保留原配置副本。",
                        switch.file,switch.key,on,!on
                    );
                    if confirm(&format!("{action}{}",switch.title),&description) {
                        match switch.toggle(&self.root) {
                            Ok(path)=>{
                                self.config_status = format!("{} 已修改，原文件备份位于 {}", switch.file, path.display());
                                self.error.clear();
                                refresh=true;
                            }
                            Err(e)=>self.error=format!("{e:#}"),
                        }
                    }
                }
            });
            ui.small(format!("{}    B:{}", switch.file, switch.key));
        }
        if refresh {
            self.switches = settings::list(&self.root, &self.catalog.pages[2]);
        }
    }
}
