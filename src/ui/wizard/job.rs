use super::{Step, Wizard};
use crate::update::{self, Outcome, Plan};
use anyhow::Result;
use eframe::egui::{Context, ViewportCommand};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::{path::PathBuf, sync::mpsc, thread, time::Duration};
use update::download::{self, Pack};

enum Completed {
    Downloaded(PathBuf),
    Checked(Box<Plan>),
    Installed(Outcome),
}

pub(super) struct Job {
    pub message: String,
    cancel: Option<Arc<AtomicBool>>,
    rx: mpsc::Receiver<String>,
    worker: thread::JoinHandle<Result<Completed>>,
}

impl Job {
    pub fn cancel_button(&self, ui: &mut eframe::egui::Ui) {
        if let Some(cancel) = &self.cancel {
            if cancel.load(Ordering::Relaxed) {
                ui.label("正在等待网络请求结束并清理临时文件…");
            } else if ui.button("取消下载").clicked() {
                cancel.store(true, Ordering::Relaxed);
            }
        }
    }
}

impl Wizard {
    pub(super) fn launch(&mut self) {
        self.start_job(None);
    }

    pub(super) fn start_job(&mut self, pack: Option<Pack>) {
        let cancel = pack.as_ref().map(|_| Arc::new(AtomicBool::new(false)));
        let flag = cancel.clone();
        let plan = self.plan.take();
        let request = self.request.clone();
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let progress = |s: &str| {
                let _ = tx.send(s.to_owned());
            };
            if let (Some(pack), Some(stop)) = (pack, flag) {
                return download::download(&pack, &request.old, &stop, &progress)
                    .map(Completed::Downloaded);
            }
            match plan {
                Some(plan) => plan.run(&progress).map(Completed::Installed),
                None => update::inspect(request, &progress)
                    .map(Box::new)
                    .map(Completed::Checked),
            }
        });
        self.job = Some(Job {
            worker,
            cancel,
            rx,
            message: "正在准备文件…".into(),
        });
    }

    pub(super) fn poll(&mut self, ctx: &Context) -> Option<PathBuf> {
        let job = self.job.as_mut()?;
        if !job.worker.is_finished() {
            if let Some(text) = job.rx.try_iter().last() {
                job.message = text;
            }
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            ctx.request_repaint_after(Duration::from_millis(100));
            return None;
        }
        let result = self
            .job
            .take()?
            .worker
            .join()
            .unwrap_or_else(|_| Err(anyhow::anyhow!("更新任务异常中断，请先检查备份目录。")));
        self.confirmed = false;
        match result {
            Ok(Completed::Downloaded(path)) => {
                self.request.package = path;
                if self.request.clone_old {
                    self.launch();
                } else {
                    self.step = Step::Data;
                }
            }
            Ok(Completed::Checked(plan)) => {
                self.step = Step::Review;
                self.plan = Some(plan);
            }
            Ok(Completed::Installed(outcome)) => {
                self.step = Step::Finish;
                let game = outcome.game.clone();
                self.result = Some(outcome);
                return game.is_dir().then_some(game);
            }
            Err(e) => {
                self.step = Step::Package;
                self.error = format!("{e:#}");
            }
        }
        None
    }
}
