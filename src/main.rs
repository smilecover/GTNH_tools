#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod addons;
mod backup;
mod instance;
mod library;
mod settings;
mod ui;
mod update;
mod wiki;

#[cfg(test)]
mod tests;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        #[cfg(target_os = "linux")]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11;
            if std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty()) {
                builder.with_x11();
            }
        })),
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([980.0, 640.0])
            .with_min_inner_size([780.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "GTNH Tools · 整合包管理",
        options,
        Box::new(|cc| Ok(Box::new(ui::Manager::new(&cc.egui_ctx)))),
    )
}
