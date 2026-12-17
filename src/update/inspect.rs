use super::{Mode, Plan, Request, archive, choices, files, layout, rules, size, version};
use crate::instance::Section;
use anyhow::{Context, Result, ensure};

pub fn inspect(request: Request, progress: &dyn Fn(&str)) -> Result<Plan> {
    version::check(&request.from, &request.to)?;
    let server = request.mode == Mode::Server;
    layout::validate(&request.old, server)?;
    let zipped = request.package.is_file();
    let separate = zipped || request.clone_old;
    let output = layout::destination(&request, separate)?;
    let parent = output.parent().context("不能直接更新磁盘根目录")?;
    let extraction = if zipped {
        Some(archive::unpack(&request.package, parent, progress)?)
    } else {
        None
    };
    let new_game = match &extraction {
        Some(temp) => archive::game(temp.path())?,
        None => crate::instance::locate(&request.package)?,
    };
    files::independent(&request.old, &new_game)?;
    layout::validate(&new_game, server)?;
    let template = if separate && !server {
        layout::prism(&new_game)?
    } else {
        &new_game
    };

    progress("正在检查存档、文件链接和磁盘空间");
    let mut selected = Vec::new();
    for item in choices(request.mode) {
        if request.selected.iter().any(|path| path == item.path)
            && request.old.join(item.path).try_exists()?
        {
            selected.push(item.path.to_owned());
        }
    }
    let worlds = match request.mode {
        Mode::Server => {
            let name = rules::world_name(&request.old)?;
            selected.push(name.clone());
            ensure!(
                selected.iter().any(|p| p == "server.properties"),
                "请保留服务器设置，以便正确加载世界。"
            );
            vec![name]
        }
        Mode::Local => Section::Saves
            .entries(&request.old)?
            .into_iter()
            .filter_map(|p| {
                p.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .collect(),
        Mode::Online => Vec::new(),
    };
    if !request.clone_old {
        ensure!(
            !selected.is_empty(),
            "没有找到可迁移的数据。请检查是否选对了旧实例和玩法。"
        );
        ensure!(
            worlds.is_empty() || server || selected.iter().any(|p| p == "saves"),
            "请保留单机存档。只想迁移联机记录时，请在第一步选择「联机玩家」。"
        );
    }

    let conflicts = selected
        .iter()
        .filter(|s| new_game.join(s).exists())
        .cloned()
        .collect();
    let old_size = files::measure(&request.old)?;
    let new_size = files::measure(template)?;
    let export_size = if separate && layout::needs_import(&request) {
        old_size + new_size
    } else {
        0
    };
    let required = old_size * 2 + new_size + export_size + 64 * 1024 * 1024;
    let free = fs4::available_space(parent)?;
    ensure!(
        free >= required,
        "目标磁盘剩余 {}，预计需要 {}（含备份）。请腾出空间后重试。",
        size(free),
        size(required)
    );
    let plan = Plan {
        request,
        new_game,
        output,
        separate,
        selected,
        conflicts,
        required,
        free,
        worlds,
        _extraction: extraction,
    };
    plan.protect_worlds()?;
    Ok(plan)
}
