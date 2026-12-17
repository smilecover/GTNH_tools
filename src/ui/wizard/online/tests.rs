use super::*;
use crate::ui::wizard::{Step, Wizard};
use eframe::egui::{Context, Pos2, RawInput, Rect, Shape, vec2};

#[test]
fn package_step_keeps_selected_instance_and_offers_download() {
    let ctx = Context::default();
    theme::install(&ctx);
    let sandbox = tempfile::tempdir().unwrap();
    let old = sandbox.path().join("GTNH 2.7.4");
    let mut wizard = Wizard::new(&old);
    wizard.step = Step::Package;
    wizard.online.source = Source::Mirror;
    wizard.online.packs = Source::Mirror.parse(
        false,
        r#"
        <a href="GT_New_Horizons_2.9.2_Java_8.zip"></a>
        <a href="GT_New_Horizons_2.8.4_Java_17-25.zip"></a>"#,
    );
    wizard.online.reset_choice(&mut wizard.request);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(780., 500.));
    let output = ctx.run(
        RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        },
        |ctx| {
            wizard.show(ctx);
        },
    );
    assert_eq!(wizard.request.old, old);
    assert_eq!(wizard.request.to, "2.8.4");
    assert!(!wizard.online.manual);
    for label in [
        "在线下载（推荐）",
        "GTNH 官方",
        "国内镜像 Gaytnh",
        "下载并继续",
    ] {
        assert!(output.shapes.iter().any(|item|matches!(&item.shape,
            Shape::Text(text) if text.galley.text()==label && screen.contains_rect(text.visual_bounding_rect()))),"未显示 {label}");
    }
}
