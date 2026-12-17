use eframe::egui::{
    Button, Color32, Context, FontData, FontDefinitions, FontFamily, RichText, TextStyle, Visuals,
    vec2,
};

pub const PAPER: Color32 = Color32::from_rgb(244, 247, 246);
pub const INK: Color32 = Color32::from_rgb(25, 43, 48);
pub const MUTED: Color32 = Color32::from_rgb(90, 111, 116);
pub const TEAL: Color32 = Color32::from_rgb(9, 114, 103);
pub const MINT: Color32 = Color32::from_rgb(116, 223, 191);
pub const RED: Color32 = Color32::from_rgb(177, 59, 49);

pub fn install(ctx: &Context) {
    let paths = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/simhei.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/google-noto-sans-cjk-fonts/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    ];
    let bytes = paths.into_iter().find_map(|path| std::fs::read(path).ok());
    #[cfg(target_os = "linux")]
    let bytes = bytes.or_else(|| {
        let output = std::process::Command::new("fc-match")
            .args(["-f", "%{file}", "sans:lang=zh-cn"])
            .output()
            .ok()?;
        std::fs::read(std::str::from_utf8(&output.stdout).ok()?).ok()
    });
    if let Some(bytes) = bytes {
        let mut fonts = FontDefinitions::default();
        fonts
            .font_data
            .insert("cjk".into(), FontData::from_owned(bytes));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts
                .families
                .get_mut(&family)
                .unwrap()
                .insert(0, "cjk".into());
        }
        ctx.set_fonts(fonts);
    }

    let mut visuals = Visuals::light();
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = TEAL;
    visuals.selection.stroke.color = Color32::WHITE;
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = vec2(10.0, 10.0);
        style.spacing.button_padding = vec2(12.0, 7.0);
        style.spacing.interact_size.y = 32.0;
        for key in [TextStyle::Body, TextStyle::Button] {
            style.text_styles.get_mut(&key).unwrap().size = 15.0;
        }
    });
}

pub fn primary(label: &str) -> Button<'_> {
    Button::new(RichText::new(label).color(Color32::WHITE))
        .fill(TEAL)
        .rounding(6.0)
}
