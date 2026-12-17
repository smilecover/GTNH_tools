use super::{Config, Source};
use anyhow::{Context, Result, ensure};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub(super) fn read(root: &Path, source: Source) -> Result<String> {
    let mut path = root.to_owned();
    for name in Path::new(source.file()) {
        path.push(name);
        let meta = fs::symlink_metadata(&path)
            .context("无法读取，若文件尚未生成，请启动一次游戏或服务端后退出")?;
        ensure!(!crate::backup::is_link(&meta), "不修改链接文件或目录");
    }
    ensure!(fs::metadata(&path)?.len() < 4_000_000, "文件过大");
    Ok(fs::read_to_string(path)?)
}

fn write(path: &Path, text: &str) -> Result<()> {
    let mut temp = NamedTempFile::new_in(path.parent().context("无法确定配置目录")?)?;
    temp.write_all(text.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

impl Config {
    pub fn preview(&self) -> Result<String> {
        let mut lines = vec![];
        for doc in &self.docs {
            if !doc.fields.iter().any(|field| field.changed()) {
                continue;
            }
            doc.render()?;
            if doc.source == Source::Ranks {
                ensure!(
                    self.enabled("ranks", "enabled"),
                    "请先在主配置中启用「权限组机制」，再保存权限组额度。"
                );
            }
            for field in doc.fields.iter().filter(|f| f.changed()) {
                lines.push(format!(
                    "[{}] {}   {} → {}",
                    field.group,
                    field.label(),
                    field.original,
                    field.draft
                ));
            }
        }
        ensure!(!lines.is_empty(), "尚未修改任何选项");
        Ok(lines.join("\n"))
    }

    pub fn save(&self, root: &Path) -> Result<PathBuf> {
        self.preview()?;
        if self
            .doc(Source::Ranks)
            .is_some_and(|doc| doc.fields.iter().any(|f| f.changed()))
        {
            let main = self.doc(Source::Main).context("主配置不可用")?;
            ensure!(
                read(root, Source::Main)? == main.original,
                "主配置已变化，请重新读取后再保存权限组。"
            );
        }
        let mut changes = vec![];
        for doc in &self.docs {
            let next = doc.render()?;
            if next == doc.original {
                continue;
            }
            ensure!(
                read(root, doc.source)? == doc.original,
                "{} 已在外部修改，请重新读取后再编辑",
                doc.source.file()
            );
            changes.push((doc, next));
        }

        // 所有文件先通过检查并完成备份，然后才替换游戏目录中的配置。
        let temp = tempfile::Builder::new()
            .prefix("GTNH-SU-backup-")
            .tempdir_in(root)?;
        for (doc, _) in &changes {
            let path = temp.path().join(doc.source.file());
            fs::create_dir_all(path.parent().context("无法创建备份目录")?)?;
            write(&path, &doc.original)?;
        }
        let backup = temp.keep();
        for (index, (doc, next)) in changes.iter().enumerate() {
            let result = read(root, doc.source).and_then(|original| {
                ensure!(original == doc.original, "文件已在外部修改");
                write(&root.join(doc.source.file()), next)
            });
            if let Err(e) = result {
                let mut restored = true;
                for (previous, applied) in changes[..index].iter().rev() {
                    let target = root.join(previous.source.file());
                    restored &= read(root, previous.source).is_ok_and(|s| s == *applied)
                        && write(&target, &previous.original).is_ok();
                }
                ensure!(
                    restored,
                    "未能完全回滚，请从 {} 恢复。{e:#}",
                    backup.display()
                );
                anyhow::bail!(
                    "保存失败，未保留本次改动。备份位于 {}。{e:#}",
                    backup.display()
                );
            }
        }
        Ok(backup)
    }
}
