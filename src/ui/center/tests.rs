use super::*;
use crate::wiki;
use eframe::egui::Context;
use eframe::egui::{Pos2, RawInput, Rect, Shape, vec2};

#[test]
fn small_window_has_accessible_controls_on_each_tab() {
    let tmp = tempfile::tempdir().unwrap();
    let catalog = Catalog {
        pages: vec![wiki::Page::default(); wiki::TOPICS.len()],
        extra: vec![],
        notices: vec![],
    };
    let ctx = Context::default();
    theme::install(&ctx);
    let mut hub = Hub::new(tmp.path(), catalog);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(780.0, 500.0));
    for (tab, label) in [
        "DarkTextFix",
        "Modernity-GTNH",
        "重新读取配置",
        "由维基助手安装的项目",
        "订阅其他维基页面",
        "区块与传送",
    ]
    .iter()
    .enumerate()
    {
        hub.tab = tab;
        let frame = ctx.run(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                hub.show(ctx);
            },
        );
        assert!(
            frame.shapes.iter().any(|item| {
                matches!(&item.shape,Shape::Text(text) if text.galley.text()==*label
                && screen.contains_rect(text.visual_bounding_rect()))
            }),
            "缺少 {label}"
        );
    }
}
