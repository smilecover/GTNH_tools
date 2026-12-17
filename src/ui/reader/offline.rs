use super::theme;
use crate::wiki::{
    TOPICS,
    reading::{self, Article},
};
use eframe::egui::{ScrollArea, Ui};

#[derive(Default)]
pub(super) struct Shelf {
    pages: Vec<(Article, &'static str)>,
    query: String,
    selected: Option<usize>,
    error: String,
}

impl Shelf {
    pub fn load() -> Self {
        let mut shelf = Self::default();
        match reading::load() {
            Ok(pages) => shelf.pages = pages,
            Err(e) => shelf.error = e.to_string(),
        }
        shelf.add_help();
        shelf
    }

    pub(super) fn add_help(&mut self) {
        for (index, text) in [
            (
                3,
                "退出游戏，选中当前实例，点击「更新整合包」。选择玩法，从官方或镜像站选择版本和 Java，点击「下载并继续」。核对迁移清单后备份并更新。如果生成的是私人导入包，将它拖入支持 Prism 格式的启动器。请勿分享含个人数据的导入包。",
            ),
            (
                0,
                "选中客户端实例，打开「维基助手 → 推荐模组」。先检查支持的版本、依赖和冲突，再查看发布文件。退出游戏后安装，重启游戏生效。",
            ),
            (
                1,
                "打开「维基助手 → 资源包」，下载并安装所需资源包。启动游戏，在「选项 → 资源包」里启用，检查多个资源包的优先顺序。",
            ),
            (
                2,
                "关闭污染前先退出游戏。在「维基助手 → 快捷配置」找到污染机制，点击「关闭」。如果只想改善视野，单独关闭污染雾效即可。联机规则由服务器决定。",
            ),
            (
                6,
                "区块加载需要同时开启认领和加载。进入「维基助手 → ServerUtilities」检查开关，再到「权限组额度」检查玩家对应组的额度。保存后重启游戏。启用家与传送后可用 /sethome 基地 和 /home 基地。",
            ),
        ] {
            let topic = &TOPICS[index];
            self.pages.push((
                Article {
                    title: topic.title.into(),
                    url: topic.chinese(),
                    text: text.into(),
                },
                "工具速查",
            ));
        }
    }

    pub fn show(&mut self, ui: &mut Ui) -> Option<String> {
        if !self.error.is_empty() {
            ui.colored_label(theme::RED, &self.error);
        }
        if let Some(index) = self.selected {
            let (page, source) = &self.pages[index];
            let mut open = false;
            ui.horizontal_wrapped(|ui| {
                if ui.button("返回目录").clicked() {
                    self.selected = None;
                }
                open = ui.button("查看在线原文").clicked();
                ui.label(*source);
                ui.heading(&page.title);
            });
            ScrollArea::vertical()
                .id_salt(("text", index))
                .show(ui, |ui| {
                    for line in page.text.lines().filter(|s| !s.trim().is_empty()) {
                        ui.label(line);
                    }
                });
            return open.then(|| page.url.clone());
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading("离线阅读");
            ui.text_edit_singleline(&mut self.query);
            ui.label("按标题或正文搜索");
        });
        ui.colored_label(
            theme::MUTED,
            "在线打开文章后点击「保存此页」，即可离线阅读正文。工具速查为内置操作说明。",
        );
        let q = self.query.trim().to_lowercase();
        ScrollArea::vertical()
            .id_salt(("shelf", &q))
            .show(ui, |ui| {
                let mut found = false;
                for (i, (page, source)) in self.pages.iter().enumerate() {
                    if q.is_empty()
                        || page.title.to_lowercase().contains(&q)
                        || page.text.to_lowercase().contains(&q)
                    {
                        found = true;
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(theme::TEAL, *source);
                            if ui.link(&page.title).clicked() {
                                self.selected = Some(i);
                            }
                        });
                    }
                }
                if !found {
                    ui.label("没有找到相关文章，可切换到在线阅读搜索全站。");
                }
            });
        None
    }
}
