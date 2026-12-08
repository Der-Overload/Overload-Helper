use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackdropMode {
    Auto,
    Acrylic,
    Mica,
    Solid,
}

impl Default for BackdropMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[cfg(target_os = "windows")]
pub fn apply_window_backdrop(
    hwnd_raw: isize,
    build_number: u32,
    dark_mode: bool,
    transparency_enabled: bool,
    backdrop: BackdropMode,
) -> bool {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMSBT_MAINWINDOW, DWMSBT_NONE,
        DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    use windows_sys::Win32::UI::Controls::MARGINS;

    if hwnd_raw == 0 {
        return false;
    }

    let hwnd: HWND = hwnd_raw as *mut std::ffi::c_void;

    unsafe {
        let dark_val: i32 = if dark_mode { 1 } else { 0 };
        let hr = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark_val as *const i32 as *const std::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
        if hr != 0 {
            let _ = DwmSetWindowAttribute(
                hwnd,
                19,
                &dark_val as *const i32 as *const std::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }

        if build_number >= 22000 {
            let corner_pref: i32 = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &corner_pref as *const i32 as *const std::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }

        if build_number >= 22621 {
            if !transparency_enabled || backdrop == BackdropMode::Solid {
                let none_val: i32 = DWMSBT_NONE;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_SYSTEMBACKDROP_TYPE as u32,
                    &none_val as *const i32 as *const std::ffi::c_void,
                    std::mem::size_of::<i32>() as u32,
                );
                let zero_margins = MARGINS {
                    cxLeftWidth: 0,
                    cxRightWidth: 0,
                    cyTopHeight: 0,
                    cyBottomHeight: 0,
                };
                let _ = DwmExtendFrameIntoClientArea(hwnd, &zero_margins);
                return false;
            }

            let margins = MARGINS {
                cxLeftWidth: -1,
                cxRightWidth: -1,
                cyTopHeight: -1,
                cyBottomHeight: -1,
            };
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);

            let backdrop_val: i32 = match backdrop {
                BackdropMode::Mica => DWMSBT_MAINWINDOW,
                BackdropMode::Auto | BackdropMode::Acrylic => DWMSBT_TRANSIENTWINDOW,
                BackdropMode::Solid => DWMSBT_NONE,
            };
            let res = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE as u32,
                &backdrop_val as *const i32 as *const std::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            return res == 0;
        }
    }

    false
}

#[cfg(not(target_os = "windows"))]
pub fn apply_window_backdrop(
    _hwnd_raw: isize,
    _build_number: u32,
    _dark_mode: bool,
    _transparency_enabled: bool,
    _backdrop: BackdropMode,
) -> bool {
    false
}
