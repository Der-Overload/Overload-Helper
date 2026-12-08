#[cfg(target_os = "windows")]
pub fn apply_window_chrome(hwnd_raw: isize, build_number: u32, dark_mode: bool) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_ROUND,
    };

    if hwnd_raw == 0 {
        return;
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
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_window_chrome(_hwnd_raw: isize, _build_number: u32, _dark_mode: bool) {}

#[cfg(target_os = "windows")]
pub fn apply_window_icon(hwnd_raw: isize) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR,
        SM_CXICON, SM_CXSMICON, WM_SETICON,
    };

    if hwnd_raw == 0 {
        return;
    }
    let hwnd: HWND = hwnd_raw as *mut std::ffi::c_void;

    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        if module.is_null() {
            return;
        }
        let dpi = match GetDpiForWindow(hwnd) {
            0 => 96,
            value => value,
        };
        for (slot, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
            let size = GetSystemMetricsForDpi(metric, dpi);
            if size <= 0 {
                continue;
            }
            let icon = LoadImageW(module, 1 as windows_sys::core::PCWSTR, IMAGE_ICON, size, size, LR_DEFAULTCOLOR);
            if icon.is_null() {
                continue;
            }
            let previous = SendMessageW(hwnd, WM_SETICON, slot as usize, icon as isize);
            if previous != 0 {
                DestroyIcon(previous as *mut std::ffi::c_void);
            }
        }
    }
}
