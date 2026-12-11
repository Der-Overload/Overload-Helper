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

    let proportional = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut semibold_family = Vec::new();
    let mut icon_family = Vec::new();
    for (key, files, family) in [
        ("win_segoe_sb", &["seguisb.ttf"][..], &mut semibold_family),
        ("win_icons", &["SegoeIcons.ttf", "segmdl2.ttf"][..], &mut icon_family),
    ] {
        if let Some(bytes) = files
            .iter()
            .find_map(|file| std::fs::read(fonts_dir.join(file)).ok())
        {
            fonts.font_data.insert(
                key.to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            family.push(key.to_owned());
        }
        family.extend(proportional.iter().cloned());
    }
    fonts.families.insert(
        egui::FontFamily::Name(ui::widgets::FONT_SEMIBOLD.into()),
        semibold_family,
    );
    fonts.families.insert(
        egui::FontFamily::Name(ui::widgets::FONT_ICONS.into()),
        icon_family,
    );

    ctx.set_fonts(fonts);
}

#[cfg(target_os = "windows")]
fn focus_running_instance() -> bool {
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS,
    };
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    let wide = |text: &str| text.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let mutex_name = wide("Local\\OverloadOptimizer");
    let class_name = wide("Window Class");
    let title = wide("Overload Optimizer");
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let (handle, running) = unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr());
            let error = GetLastError();
            let running = if handle.is_null() {
                error == ERROR_ACCESS_DENIED
            } else {
                error == ERROR_ALREADY_EXISTS
            };
            (handle, running)
        };
        if !running {
            return false;
        }
        let found = unsafe {
            let hwnd = FindWindowW(class_name.as_ptr(), title.as_ptr());
            if !hwnd.is_null() {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
            }
            !hwnd.is_null()
        };
        if !handle.is_null() {
            unsafe {
                CloseHandle(handle);
            }
        }
        if found || Instant::now() >= deadline {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(not(target_os = "windows"))]
fn focus_running_instance() -> bool {
    false
}

fn main() -> eframe::Result {
    if focus_running_instance() {
        return Ok(());
    }
    let viewport = egui::ViewportBuilder::default()
        .with_title("Overload Optimizer")
        .with_inner_size([1080.0, 680.0])
        .with_min_inner_size([840.0, 540.0])
        .with_decorations(false)
        .with_icon(Arc::new(egui::IconData::default()));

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
