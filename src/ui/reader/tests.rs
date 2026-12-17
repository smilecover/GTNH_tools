use super::*;
use egui::{Pos2, RawInput, Rect, Shape, vec2};

#[test]
fn external_sites_require_explicit_opening() {
    let mut reader = Reader::home();
    reader.navigate("https://github.com/GTNewHorizons".into());
    assert_eq!(reader.address, HOME);
    assert_eq!(reader.external.unwrap().domain(), Some("github.com"));
}

#[test]
fn small_window_has_online_and_offline_controls() {
    let ctx = Context::default();
    theme::install(&ctx);
    let mut reader = Reader::home();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(780., 500.));
    for offline in [false, true] {
        if offline {
            let mut shelf = Shelf::default();
            shelf.add_help();
            reader.shelf = Some(shelf);
        }
        let input = RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                reader.toolbar(ui);
                ui.separator();
                if let Some(shelf) = &mut reader.shelf {
                    shelf.show(ui);
                } else {
                    assert!(ui.available_height() > 300.);
                }
            });
        });
        let expected = if offline {
            ["返回工具", "在线阅读", "工具速查", "命令与配置"]
        } else {
            ["返回工具", "保存此页", "搜索", "离线阅读"]
        };
        for label in expected {
            assert!(output.shapes.iter().any(|item|{
                matches!(&item.shape, Shape::Text(text) if text.galley.text()==label && screen.contains_rect(text.visual_bounding_rect()))
            }),"缺少 {label}");
        }
    }
}
