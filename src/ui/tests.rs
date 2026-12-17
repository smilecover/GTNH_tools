use super::{Library, Manager, Section};
use crate::tests::Sandbox;
use eframe::egui::{Context, Pos2, RawInput, Rect, Shape, vec2};
use std::fs;

/// 在最小窗口尺寸下排版，检查主要按钮和文件名可见。
fn labels(ctx: &Context, app: &mut Manager) -> Vec<String> {
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(780.0, 500.0));
    let input = RawInput {
        screen_rect: Some(screen),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| app.show(ctx));
    output
        .shapes
        .into_iter()
        .filter_map(|item| {
            if let Shape::Text(text) = item.shape {
                let rect = text.visual_bounding_rect();
                if screen.contains_rect(rect) && item.clip_rect.intersects(rect) {
                    return Some(text.galley.text().to_owned());
                }
            }
            None
        })
        .collect()
}

#[test]
fn welcome_and_instance_tabs_render() {
    let dir = Sandbox::new();
    let file = dir.0.join("instances.json");
    let ctx = Context::default();
    let mut app = Manager::with_library(&ctx, Library::load(file));
    let welcome = labels(&ctx, &mut app);
    assert!(welcome.contains(&"选择实例文件夹".into()));
    assert!(welcome.contains(&"中文维基".into()));

    fs::create_dir_all(dir.0.join("saves/主世界")).unwrap();
    fs::write(dir.0.join("saves/主世界/level.dat"), []).unwrap();
    fs::create_dir(dir.0.join("config")).unwrap();
    fs::write(dir.0.join("config/GregTech.cfg"), []).unwrap();
    app.library.as_mut().unwrap().add(&dir.0).unwrap();
    app.select(0, Section::Saves);
    let saves = labels(&ctx, &mut app);
    assert!(saves.contains(&"维基助手".into()));
    assert!(saves.contains(&"更新整合包".into()));
    assert!(saves.contains(&"主世界".into()), "{saves:?}");
    assert!(saves.contains(&"备份存档".into()));
    app.select(0, Section::Config);
    let config = labels(&ctx, &mut app);
    assert!(config.contains(&"备份配置".into()), "{config:?}");
    assert!(config.contains(&"GregTech.cfg".into()));
    app.search = "missing".into();
    assert!(labels(&ctx, &mut app).contains(&"没有匹配的名称".into()));
    app.wizard = Some(super::wizard::Wizard::new(&dir.0));
    let wizard = labels(&ctx, &mut app);
    assert!(wizard.contains(&"下一步，准备新版".into()), "{wizard:?}");
    assert!(wizard.contains(&"你平时怎么玩？".into()));
}
