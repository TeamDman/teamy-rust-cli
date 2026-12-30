//! Windows shell identity (`AppUserModelID`, window relaunch properties, Start Menu `.lnk`
//! installation, and Explorer icon cache notifications).

#[cfg(windows)]
mod com_apartment_guard;
mod shell_identity;
mod start_menu_shortcut;
mod start_menu_shortcut_report;
mod window_shell_identity_guard;

pub use shell_identity::ShellIdentity;
pub use start_menu_shortcut::StartMenuShortcut;
pub use start_menu_shortcut_report::StartMenuShortcutReport;
#[cfg(windows)]
use std::iter;
use std::path::Path;
pub use window_shell_identity_guard::WindowShellIdentityGuard;
#[cfg(windows)]
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;

/// Explicit Windows `AppUserModelID` shared by the running process, live window property store,
/// and per-user Start Menu shortcut so Taskbar pinning and Jump Lists stay consistent.
///
/// TODO(template): replace with the generated project's `AppUserModelID`.
pub const APP_USER_MODEL_ID: &str = "TeamDman.TeamyRustCli";

/// Display name shown in the Start Menu and Taskbar relaunch/pinning metadata.
///
/// TODO(template): replace with the generated project's display name.
pub const DISPLAY_NAME: &str = "Teamy Rust CLI";

/// Start Menu shortcut filename installed under the user's `Programs` folder.
///
/// TODO(template): replace with the generated project's `.lnk` filename.
pub const SHORTCUT_FILE_NAME: &str = "Teamy Rust CLI.lnk";

/// Subcommand arguments passed when relaunching the desktop portal from Taskbar or Start Menu.
pub const LAUNCH_ARGUMENTS: &str = "gui";

/// Register [`APP_USER_MODEL_ID`] on the current process before creating any native windows.
///
/// # Errors
///
/// Returns an error if Windows rejects `SetCurrentProcessExplicitAppUserModelID`.
pub fn apply_process_app_user_model_id() -> eyre::Result<()> {
    #[cfg(windows)]
    {
        use eyre::Context as _;
        use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
        use windows::core::PCWSTR;

        let wide = wide_null_str(APP_USER_MODEL_ID);
        // SAFETY: `wide` is a live NUL-terminated UTF-16 buffer for the duration of the call.
        unsafe { SetCurrentProcessExplicitAppUserModelID(PCWSTR(wide.as_ptr())) }
            .wrap_err("SetCurrentProcessExplicitAppUserModelID failed")
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Notify Windows Explorer that icons for `paths` and shell associations may have changed.
pub fn refresh_shell_icon_cache(paths: &[&Path]) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::SHCNE_ASSOCCHANGED;
        use windows::Win32::UI::Shell::SHCNE_UPDATEITEM;
        use windows::Win32::UI::Shell::SHCNF_FLUSH;
        use windows::Win32::UI::Shell::SHCNF_IDLIST;
        use windows::Win32::UI::Shell::SHCNF_PATHW;
        use windows::Win32::UI::Shell::SHChangeNotify;

        for path in paths {
            let wide = wide_null_path(path);
            // SAFETY: `wide` is a live NUL-terminated UTF-16 path for synchronous `SHChangeNotify`.
            unsafe {
                SHChangeNotify(
                    SHCNE_UPDATEITEM,
                    SHCNF_PATHW | SHCNF_FLUSH,
                    Some(wide.as_ptr().cast()),
                    None,
                );
            }
        }
        // SAFETY: Null item pointers are the documented contract for `SHCNE_ASSOCCHANGED`.
        unsafe {
            SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
        }
    }
    #[cfg(not(windows))]
    let _ = paths;
}

#[cfg(windows)]
pub(super) fn wide_null_str(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(iter::once(0)).collect()
}

#[cfg(windows)]
pub(super) fn wide_null_path(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(iter::once(0))
        .collect()
}

#[cfg(windows)]
pub(super) fn propvariant_from_str(value: &str) -> eyre::Result<PROPVARIANT> {
    use eyre::Context as _;
    use std::mem::ManuallyDrop;
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT_0;
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT_0_0;
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT_0_0_0;
    use windows::Win32::System::Variant::VT_LPWSTR;
    use windows::Win32::UI::Shell::SHStrDupW;
    use windows::core::PCWSTR;

    let wide = wide_null_str(value);
    // SAFETY: `wide` is NUL-terminated UTF-16; `SHStrDupW` allocates task memory freed by
    // `PROPVARIANT`'s `Drop` implementation (`PropVariantClear` -> `CoTaskMemFree`).
    let duplicated = unsafe { SHStrDupW(PCWSTR(wide.as_ptr())) }
        .wrap_err("SHStrDupW failed allocating PROPVARIANT string")?;
    Ok(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_LPWSTR,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 {
                    pwszVal: duplicated,
                },
            }),
        },
    })
}
