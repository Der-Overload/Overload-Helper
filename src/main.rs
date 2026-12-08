#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod backup;
mod config;
mod i18n;
mod system;
mod tweaks;
mod ui;

use app::OverloadApp;
use std::path::PathBuf;
use std::sync::Arc;

const WINDOW_ICON_PNG: &[u8] = include_bytes!("../assets/icon_window.png");

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(WINDOW_ICON_PNG).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

pub fn load_windows_fonts(ctx: &egui::Context, include_cjk: bool) {
    let mut fonts = egui::FontDefinitions::default();
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
    let fonts_dir = PathBuf::from(sys_root).join("Fonts");

    let primary_candidates = ["segoeui.ttf", "seguisb.ttf"];
    for file in primary_candidates {
        let path = fonts_dir.join(file);
        if let Ok(bytes) = std::fs::read(&path) {
            fonts.font_data.insert(
                "win_segoe".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "win_segoe".to_owned());
            break;
        }
    }

    if include_cjk {
        let cjk_candidates = ["msyh.ttc", "msyh.ttf", "simhei.ttf"];
        for file in cjk_candidates {
            let path = fonts_dir.join(file);
            if let Ok(bytes) = std::fs::read(&path) {
                fonts.font_data.insert(
                    "win_cjk".to_owned(),
                    Arc::new(egui::FontData::from_owned(bytes)),
                );
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .push("win_cjk".to_owned());
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Overload Optimizer")
        .with_inner_size([1080.0, 680.0])
        .with_min_inner_size([840.0, 540.0])
        .with_decorations(false)
        .with_transparent(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Overload Optimizer",
        options,
        Box::new(|cc| {
            load_windows_fonts(&cc.egui_ctx, false);
            Ok(Box::new(OverloadApp::new(cc)))
        }),
    )
}
