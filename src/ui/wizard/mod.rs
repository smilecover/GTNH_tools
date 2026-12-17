mod finish;
mod job;
mod navigation;
mod online;
mod prepare;
mod review;
mod start;

use super::{Manager, theme};
use crate::update::{self, Mode, Outcome, Plan, Request};
use eframe::egui::{self, Context, Frame, RichText, ScrollArea};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Step {
    Start,
    Package,
    Data,
    Review,
    Finish,
}

pub(super) struct Wizard {
    step: Step,
    request: Request,
    plan: Option<Box<Plan>>,
    job: Option<job::Job>,
    online: online::Online,
    result: Option<Outcome>,
    error: String,
    confirmed: bool,
}

impl Manager {
    pub(super) fn show_wizard(&mut self, ctx: &Context) {
        let Some(mut wizard) = self.wizard.take() else {
            return;
        };
        if let Some(game) = wizard.poll(ctx)
            && let Ok(library) = &mut self.library
        {
            match library.add(&game) {
                Ok(index) => self.select(index, crate::instance::Section::Saves),
                Err(e) => wizard.error = format!("更新已完成，登记失败，请手动添加新版。{e}"),
            }
        }
        if wizard.show(ctx) {
            self.wizard = Some(wizard);
        } else {
            self.refresh();
        }
    }
}

impl Wizard {
    pub(super) fn new(old: &Path) -> Self {
        let mode = if old.join("server.properties").is_file() {
            Mode::Server
        } else {
            Mode::Local
        };
        let request = Request {
            old: old.into(),
            package: Default::default(),
            mode,
            clone_old: false,
            selected: defaults(mode),
            from: update::version::guess(old),
            to: String::new(),
        };
        Self {
            step: Step::Start,
            request,
            plan: None,
            job: None,
            online: Default::default(),
            result: None,
            error: String::new(),
            confirmed: false,
        }
    }

    fn show(&mut self, ctx: &Context) -> bool {
        let open = self.navigation(ctx);
        egui::CentralPanel::default()
            .frame(Frame::none().fill(theme::PAPER).inner_margin(24.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("更新整合包").strong().size(23.0));
                    ui.hyperlink_to(
                        "查看中文指南",
                        "https://gtnh.huijiwiki.com/wiki/指南:安装及更新游戏#更新整合包",
                    );
                });
                ui.horizontal(|ui| {
                    for (i, label) in ["选择玩法", "准备新版", "选择数据", "核对更新", "完成"]
                        .iter()
                        .enumerate()
                    {
                        let color = if i == self.step as usize {
                            theme::TEAL
                        } else {
                            theme::MUTED
                        };
                        ui.colored_label(color, format!("{}  {label}", i + 1));
                        ui.add_space(10.0);
                    }
                });
                ui.separator();
                if let Some(job) = &self.job {
                    ui.add_space(64.0);
                    ui.vertical_centered(|ui| {
                        ui.spinner();
                        ui.heading(&job.message);
                        job.cancel_button(ui);
                        ui.label("请保持窗口打开，暂时不要启动游戏。");
                    });
                    return;
                }
                ScrollArea::vertical().id_salt(self.step).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match self.step {
                        Step::Start => self.start(ui),
                        Step::Package => self.package(ui),
                        Step::Data => self.data(ui),
                        Step::Review => self.review(ui),
                        Step::Finish => self.finish(ui),
                    }
                });
            });
        open
    }
}

fn defaults(mode: Mode) -> Vec<String> {
    update::choices(mode)
        .into_iter()
        .filter(|item| item.default)
        .map(|item| item.path.to_owned())
        .collect()
}
