use super::theme;
use crate::settings::su::{Field, Value};
use eframe::egui::{ComboBox, TextEdit, Ui};

pub(super) fn row(ui: &mut Ui, field: &mut Field) {
    ui.separator();
    let id = ui.make_persistent_id((&field.group, &field.key));
    ui.push_id(id, |ui| {
        ui.horizontal_wrapped(|ui| {
            let label = field.label().to_owned();
            match field.kind {
                Value::Bool => {
                    let mut enabled = field.draft == "true";
                    if ui.checkbox(&mut enabled, label).changed() {
                        field.draft = enabled.to_string();
                    }
                }
                Value::Choice(choices) => {
                    ui.label(label);
                    ComboBox::from_id_salt("value")
                        .selected_text(&field.draft)
                        .show_ui(ui, |ui| {
                            for choice in choices {
                                ui.selectable_value(
                                    &mut field.draft,
                                    (*choice).to_owned(),
                                    *choice,
                                );
                            }
                        });
                }
                _ => {
                    ui.label(label);
                    ui.add(TextEdit::singleline(&mut field.draft).desired_width(100.0));
                    let color = if field.kind.valid(&field.draft) {
                        theme::MUTED
                    } else {
                        theme::RED
                    };
                    ui.colored_label(color, field.kind.hint());
                }
            }
            if field.changed() && ui.button(format!("还原为 {}", field.original)).clicked() {
                field.draft.clone_from(&field.original);
            }
        });
    });
    ui.small(format!("{}  /  {}", field.group, field.key));
}
