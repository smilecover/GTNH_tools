use super::{Manager, theme};
use eframe::egui::{Color32, Pos2, RichText, Sense, Shape, Stroke, Ui, vec2};

impl Manager {
    pub(super) fn welcome(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() - 330.0).max(0.0) * 0.45);
            illustration(ui);
            ui.add_space(8.0);
            ui.label(RichText::new("添加第一个 GTNH 实例").size(26.0).strong());
            ui.label(
                RichText::new("选择包含 mods、config 或 saves 的游戏目录。").color(theme::MUTED),
            );
            ui.label(
                RichText::new("也可以选择 .minecraft 或 minecraft 的上级目录。")
                    .color(theme::MUTED),
            );
            ui.add_space(12.0);
            if ui
                .add_sized([184.0, 44.0], theme::primary("选择实例文件夹"))
                .clicked()
            {
                self.add_instance();
            }
        });
    }
}

fn illustration(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(200.0, 124.0), Sense::hover());
    let center = rect.center();
    let gold = Color32::from_rgb(242, 181, 79);
    cube(ui, center + vec2(0.0, -30.0), gold);
    cube(ui, center + vec2(-34.0, 1.0), theme::MINT);
    cube(ui, center + vec2(34.0, 1.0), theme::MINT);
    cube(ui, center + vec2(0.0, 19.0), theme::MINT);
}

fn cube(ui: &Ui, center: Pos2, color: Color32) {
    let top = center - vec2(0.0, 30.0);
    let left = center - vec2(31.0, 14.0);
    let right = center + vec2(31.0, -14.0);
    let front = center + vec2(0.0, 2.0);
    let down = vec2(0.0, 33.0);
    let faces = [
        (vec![left, top, right, front], color),
        (
            vec![left, front, front + down, left + down],
            color.gamma_multiply(0.8),
        ),
        (vec![front, right, right + down, front + down], theme::TEAL),
    ];
    for (points, fill) in faces {
        ui.painter()
            .add(Shape::convex_polygon(points, fill, Stroke::NONE));
    }
}
