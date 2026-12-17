use super::{
    Hub,
    jobs::{Output, confirm},
    theme,
};
use crate::{
    addons,
    wiki::{Item, Kind},
};
use eframe::egui::{self, Color32, Frame, RichText, ScrollArea, Ui};
use std::thread;

impl Hub {
    pub(super) fn browse(&mut self, ui: &mut Ui, kind: Kind) {
        if !self.files.is_empty() {
            self.choose_asset(ui);
            return;
        }
        let items = self.catalog.entries(kind);
        let index = if kind == Kind::Mod { 0 } else { 1 };
        self.source(ui, index);
        if self.root.join("server.properties").exists() {
            ui.colored_label(
                theme::RED,
                "当前是服务端。此处仅供浏览，客户端模组和资源包不能装入此目录。",
            );
        } else {
            ui.label("按需选择，先查看冲突、适用版本和前置要求。维基收录不保证兼容。");
        }
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.query).hint_text("搜索名称、功能或作者"));
            ui.label(format!("共 {} 项", items.len()));
            if !self.root.join("server.properties").exists()
                && ui
                    .add_enabled(self.job.is_none(), egui::Button::new("安装已下载的文件"))
                    .clicked()
            {
                self.local_file(kind);
            }
        });
        let query = self.query.trim().to_lowercase();
        ScrollArea::vertical()
            .id_salt((index, &query))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for item in items {
                    if !query.is_empty()
                        && !format!("{} {} {}", item.name, item.details, item.link)
                            .to_lowercase()
                            .contains(&query)
                    {
                        continue;
                    }
                    Frame::none()
                        .fill(Color32::WHITE)
                        .rounding(7.0)
                        .inner_margin(12.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(&item.name).strong().size(17.0));
                                if addons::supports(&item)
                                    && ui
                                        .add_enabled(
                                            self.job.is_none(),
                                            theme::primary("查看发布文件"),
                                        )
                                        .clicked()
                                {
                                    self.lookup(kind, item.clone());
                                }
                                ui.hyperlink_to("项目页", &item.link);
                            });
                            ui.label(&item.details);
                        });
                }
            });
    }

    fn local_file(&mut self, kind: Kind) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Minecraft", &[kind.extension()])
            .pick_file()
        else {
            return;
        };
        let text = format!(
            "{}\n请确认来源可信、版本兼容且已退出游戏。本地文件不会自动更新。",
            path.display()
        );
        if confirm("安装本地文件", &text) {
            let root = self.root.clone();
            self.job = Some(thread::spawn(move || {
                addons::local(&root, kind, &path).map(|msg| Output::Report(vec![msg]))
            }));
            self.tab = 3;
        }
    }

    pub(super) fn lookup(&mut self, kind: Kind, item: Item) {
        self.tab = if kind == Kind::Mod { 0 } else { 1 };
        self.job = Some(thread::spawn(move || {
            addons::available(kind, &item).map(Output::Files)
        }));
    }

    fn choose_asset(&mut self, ui: &mut Ui) {
        let first = &self.files[0];
        let mut back = false;
        ui.horizontal_wrapped(|ui| {
            back = ui.button("返回推荐列表").clicked();
            ui.heading(format!("{}    {}", first.name, first.version));
            ui.hyperlink_to("核对作者与版本说明", &first.project);
        });
        if back {
            self.tab = if first.kind == Kind::Mod { 0 } else { 1 };
            self.files.clear();
            return;
        }
        ui.label("作者最新正式版可能面向其他整合包版本。请先核对本人使用的 GTNH 版本，选中所需文件即可。");
        ui.checkbox(
            &mut self.automatic,
            "订阅自动更新（进入维基助手并确认游戏已退出时执行）",
        );
        ScrollArea::vertical().show(ui, |ui| {
            for file in &self.files {
                ui.separator();
                ui.label(&file.filename);
                ui.label(if file.digest.is_empty() {
                    "发布方未提供校验值，仅可手动安装"
                } else {
                    "安装前将核对发布方提供的文件校验值"
                });
                let enabled = self.job.is_none()
                    && !self.root.join("server.properties").exists()
                    && (!self.automatic || !file.digest.is_empty());
                if !ui.add_enabled(enabled, theme::primary("下载并安装")).clicked() {
                    continue;
                }
                let dir = self.root.join(file.kind.folder());
                let message = format!(
                    "来源 {}\n文件 {}\n位置 {}\n\n模组可执行代码。请确认信任作者、版本兼容且已退出游戏。",
                    file.project, file.filename, dir.display()
                );
                if confirm("确认安装", &message) {
                    let (root, asset, auto) = (self.root.clone(), file.clone(), self.automatic);
                    self.job = Some(thread::spawn(move || {
                        addons::install(&root, asset, auto).map(|msg| Output::Report(vec![msg]))
                    }));
                    self.tab = 3;
                }
            }
        });
    }
}
