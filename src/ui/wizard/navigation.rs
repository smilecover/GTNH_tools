use super::{Step, Wizard, theme};
use crate::update::version;
use anyhow::{Result, ensure};
use eframe::egui::{self, Align, Color32, Context, Frame, Layout};

impl Wizard {
    pub(super) fn navigation(&mut self, ctx: &Context) -> bool {
        let mut open = true;
        egui::TopBottomPanel::bottom("update_actions")
            .frame(Frame::none().fill(Color32::WHITE).inner_margin(16.0))
            .show(ctx, |ui| {
                if !self.error.is_empty() {
                    ui.colored_label(theme::RED, &self.error);
                }
                if self.job.is_some() {
                    ui.label("处理期间会暂时阻止关闭窗口，避免文件写入中断。");
                    return;
                }
                if self.step == Step::Review {
                    ui.checkbox(
                        &mut self.confirmed,
                        "我已核对新旧目录和版本，退出游戏、服务端及启动器，同意按以上清单更新。",
                    );
                }
                ui.horizontal(|ui| {
                    if self.step != Step::Finish && ui.button("退出向导").clicked() {
                        open = false;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let title = match self.step {
                            Step::Start => "下一步，准备新版",
                            Step::Package if self.needs_download() => "下载并继续",
                            Step::Package if !self.request.clone_old => "下一步，选择数据",
                            Step::Package | Step::Data => "检查文件和空间",
                            Step::Review => "备份并更新",
                            Step::Finish => "返回实例列表",
                        };
                        let enabled = if self.step == Step::Package && self.needs_download() {
                            self.online.selected().is_some_and(|p| {
                                version::check(&self.request.from, &p.version).is_ok()
                            })
                        } else {
                            self.step != Step::Review || self.confirmed
                        };
                        if ui.add_enabled(enabled, theme::primary(title)).clicked() {
                            self.error.clear();
                            if self.step == Step::Finish {
                                open = false;
                            } else if let Err(e) = self.advance() {
                                self.error = e.to_string();
                            }
                        }
                        if !matches!(self.step, Step::Start | Step::Finish)
                            && ui.button("上一步").clicked()
                        {
                            self.back();
                        }
                    });
                });
            });
        open
    }

    fn needs_download(&self) -> bool {
        !self.online.manual && !self.request.package.is_file()
    }

    fn advance(&mut self) -> Result<()> {
        match self.step {
            Step::Start => self.step = Step::Package,
            Step::Package if self.needs_download() => {
                let pack = self
                    .online
                    .selected()
                    .ok_or_else(|| anyhow::anyhow!("请先选择目标版本"))?
                    .clone();
                version::check(&self.request.from, &pack.version)?;
                self.request.to = pack.version.clone();
                self.start_job(Some(pack));
            }
            Step::Package => {
                ensure!(
                    self.request.package.exists(),
                    "请先选择安装好的新版目录或刚下载的 ZIP。"
                );
                version::check(&self.request.from, &self.request.to)?;
                if self.request.clone_old {
                    self.launch();
                } else {
                    self.step = Step::Data;
                }
            }
            Step::Data | Step::Review => self.launch(),
            Step::Finish => {}
        }
        Ok(())
    }

    fn back(&mut self) {
        self.error.clear();
        self.confirmed = false;
        self.plan = None;
        self.step = match self.step {
            Step::Review if !self.request.clone_old => Step::Data,
            Step::Data | Step::Review => Step::Package,
            _ => Step::Start,
        };
    }
}
