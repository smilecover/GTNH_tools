use super::Manager;
use crate::{backup, instance::Section};
use eframe::egui::{Context, ViewportCommand};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::{path::Path, process::Command, thread, time::Duration};

impl Manager {
    pub(super) fn add_instance(&mut self) {
        let Some(folder) = FileDialog::new()
            .set_title("选择 GTNH 实例或游戏目录")
            .pick_folder()
        else {
            return;
        };
        if let Ok(library) = &mut self.library {
            match library.add(&folder) {
                Ok(index) => self.select(index, Section::Saves),
                Err(e) => self.status = Err(e.to_string()),
            }
        }
    }

    pub(super) fn forget(&mut self) {
        let Ok(library) = &mut self.library else {
            return;
        };
        let root = &library.roots()[self.selected];
        let answer = MessageDialog::new()
            .set_title("从列表移除实例")
            .set_description(format!(
                "仅移除登记记录，所有游戏文件都会保留。\n\n{}",
                root.display()
            ))
            .set_buttons(MessageButtons::OkCancel)
            .show();
        if answer == MessageDialogResult::Ok {
            match library.forget(self.selected) {
                Ok(()) => {
                    self.select(0, Section::Saves);
                    if self.roots().is_empty() {
                        self.status = Ok("已移除登记记录，游戏文件已保留。".into());
                    }
                }
                Err(e) => self.status = Err(e.to_string()),
            }
        }
    }

    pub(super) fn reveal(&mut self, path: &Path) {
        let folder = if path.is_file() {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        if !folder.is_dir() {
            self.status = Err("找不到该目录，请刷新列表。".into());
            return;
        }
        if let Err(e) = open_folder(folder) {
            self.status = Err(format!("无法打开目录，{e}"));
        }
    }

    pub(super) fn start_backup(&mut self, path: &Path) {
        let Some(destination) = FileDialog::new()
            .set_title("请先退出游戏，再选择备份保存位置")
            .pick_folder()
        else {
            return;
        };
        let source = path.to_owned();
        self.backup = Some(thread::spawn(move || backup::create(&source, &destination)));
    }

    pub(super) fn poll_backup(&mut self, ctx: &Context) {
        let Some(job) = &self.backup else { return };
        if !job.is_finished() {
            ctx.request_repaint_after(Duration::from_millis(150));
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            }
            return;
        }
        let result = self.backup.take().unwrap().join();
        self.status = match result {
            Ok(Ok(path)) => Ok(format!("备份完成  /  {}", path.display())),
            Ok(Err(error)) => Err(format!("备份失败，{error}")),
            Err(_) => Err("备份任务异常中断".into()),
        };
    }
}

pub(super) fn open_folder(folder: &Path) -> std::io::Result<()> {
    let program = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(program).arg(folder).spawn().map(|_| ())
}
