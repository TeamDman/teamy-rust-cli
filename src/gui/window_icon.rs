//! Apply the executable's embedded `main_icon` resource to the native window class and HWND.

use eframe::CreationContext;
use eyre::Result;

/// Apply the executable's embedded `main_icon` resource to both the window class
/// (`GCLP_HICON` / `GCLP_HICONSM`, so torn-off secondary windows inherit it automatically)
/// and the live root `HWND` (`WM_SETICON` for `ICON_BIG` and `ICON_SMALL`).
///
/// Falls back to `cloud_terrastodon_ui_shell::bundled_window_icon::apply` when `main_icon`
/// is absent (for example, if a consumer embeds its icon under `APP_ICON`).
///
/// # Errors
///
/// Returns an error if the Win32 window handle or icon resource cannot be loaded.
#[cfg(windows)]
pub fn apply(cc: &CreationContext<'_>) -> Result<()> {
    use cloud_terrastodon_ui_shell::bundled_window_icon;
    use eyre::Context as _;
    use eyre::ensure;
    use raw_window_handle::HasWindowHandle as _;
    use raw_window_handle::RawWindowHandle;
    use std::ffi::c_void;
    use windows::Win32::Foundation::HINSTANCE;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::Foundation::WPARAM;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::GCLP_HICON;
    use windows::Win32::UI::WindowsAndMessaging::GCLP_HICONSM;
    #[cfg(target_pointer_width = "64")]
    use windows::Win32::UI::WindowsAndMessaging::GetClassLongPtrW;
    #[cfg(target_pointer_width = "32")]
    use windows::Win32::UI::WindowsAndMessaging::GetClassLongW;
    use windows::Win32::UI::WindowsAndMessaging::GetSystemMetrics;
    use windows::Win32::UI::WindowsAndMessaging::ICON_BIG;
    use windows::Win32::UI::WindowsAndMessaging::ICON_SMALL;
    use windows::Win32::UI::WindowsAndMessaging::IMAGE_ICON;
    use windows::Win32::UI::WindowsAndMessaging::LR_SHARED;
    use windows::Win32::UI::WindowsAndMessaging::LoadImageW;
    use windows::Win32::UI::WindowsAndMessaging::SM_CXICON;
    use windows::Win32::UI::WindowsAndMessaging::SM_CXSMICON;
    use windows::Win32::UI::WindowsAndMessaging::SM_CYICON;
    use windows::Win32::UI::WindowsAndMessaging::SM_CYSMICON;
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
    #[cfg(target_pointer_width = "64")]
    use windows::Win32::UI::WindowsAndMessaging::SetClassLongPtrW;
    #[cfg(target_pointer_width = "32")]
    use windows::Win32::UI::WindowsAndMessaging::SetClassLongW;
    use windows::Win32::UI::WindowsAndMessaging::WM_SETICON;
    use windows::core::PCWSTR;
    use windows::core::w;

    const MAIN_ICON: PCWSTR = w!("main_icon");

    let RawWindowHandle::Win32(window) = cc
        .window_handle()
        .wrap_err("reading Win32 window handle for embedded icon")?
        .as_raw()
    else {
        eyre::bail!("expected a Win32 window handle");
    };
    let hwnd = HWND(window.hwnd.get() as *mut c_void);

    // SAFETY: Null queries the running executable module, borrowed for the process lifetime.
    let module = HINSTANCE::from(unsafe { GetModuleHandleW(None) }?);

    for (slot, class_index, cx, cy) in [
        (ICON_BIG, GCLP_HICON, SM_CXICON, SM_CYICON),
        (ICON_SMALL, GCLP_HICONSM, SM_CXSMICON, SM_CYSMICON),
    ] {
        // SAFETY: Standard Win32 icon dimension metric constants.
        let width = unsafe { GetSystemMetrics(cx) };
        // SAFETY: Paired vertical icon dimension metric constant.
        let height = unsafe { GetSystemMetrics(cy) };
        // SAFETY: `MAIN_ICON` is a static resource name; `LR_SHARED` leaves ownership with Windows.
        let Ok(icon) = (unsafe {
            LoadImageW(
                Some(module),
                MAIN_ICON,
                IMAGE_ICON,
                width,
                height,
                LR_SHARED,
            )
        }) else {
            return bundled_window_icon::apply(cc);
        };
        let handle = icon.0 as isize;
        // Set class defaults so torn-off secondary winit windows inherit `main_icon`.
        #[cfg(target_pointer_width = "64")]
        let current = {
            // SAFETY: Current GUI thread owns this process-local winit class; `handle` is shared.
            unsafe { SetClassLongPtrW(hwnd, class_index, handle) };
            // SAFETY: Read back the same class slot on the live HWND.
            unsafe { GetClassLongPtrW(hwnd, class_index) }
        };
        #[cfg(target_pointer_width = "32")]
        let current = {
            // SAFETY: Current GUI thread owns this process-local winit class; `handle` is shared.
            unsafe { SetClassLongW(hwnd, class_index, i32::from_ne_bytes(handle.to_ne_bytes())) };
            // SAFETY: Read back the same class slot on the live HWND.
            usize::try_from(unsafe { GetClassLongW(hwnd, class_index) })?
        };
        ensure!(
            current == icon.0.addr(),
            "failed updating window class icon slot"
        );
        // SAFETY: Live root HWND borrowed from `CreationContext`; `WM_SETICON` borrows shared HICON.
        unsafe {
            SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(usize::try_from(slot)?)),
                Some(LPARAM(handle)),
            )
        };
    }

    Ok(())
}

/// No-op on non-Windows platforms.
///
/// # Errors
///
/// Never returns an error outside Windows.
#[cfg(not(windows))]
pub fn apply(_cc: &CreationContext<'_>) -> Result<()> {
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use eyre::Result;
    use windows::Win32::Foundation::HINSTANCE;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::IMAGE_ICON;
    use windows::Win32::UI::WindowsAndMessaging::LR_SHARED;
    use windows::Win32::UI::WindowsAndMessaging::LoadImageW;
    use windows::core::w;

    #[test]
    fn embedded_main_icon_loads_at_standard_metrics() -> Result<()> {
        // SAFETY: Null queries the running test binary module (`build.rs` embeds `resources/app.rc` into tests).
        let module = HINSTANCE::from(unsafe { GetModuleHandleW(None) }?);
        for size in [16, 24, 32, 48] {
            // SAFETY: Loads the shared `main_icon` resource declared in `resources/app.rc`.
            let handle = unsafe {
                LoadImageW(
                    Some(module),
                    w!("main_icon"),
                    IMAGE_ICON,
                    size,
                    size,
                    LR_SHARED,
                )
            }?;
            assert!(
                !handle.is_invalid(),
                "LoadImageW returned invalid handle for {size}x{size}"
            );
        }
        Ok(())
    }
}
