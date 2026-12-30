//! Validated Windows shell identity applied to live application windows.

use super::APP_USER_MODEL_ID;
use super::DISPLAY_NAME;
use super::LAUNCH_ARGUMENTS;
use super::WindowShellIdentityGuard;
use eyre::Context as _;
use eyre::ensure;
use std::env;
use std::path::Path;
use std::path::PathBuf;
#[cfg(windows)]
use windows::Win32::Foundation::HWND;

/// Explicit Windows Taskbar pinning and relaunch identity for an application executable.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShellIdentity {
    app_user_model_id: String,
    display_name: String,
    executable_path: PathBuf,
    launch_arguments: String,
}

impl ShellIdentity {
    /// Build shell identity for the currently running executable.
    ///
    /// # Errors
    ///
    /// Returns an error if the current executable path cannot be resolved or fails validation.
    pub fn for_current_exe() -> eyre::Result<Self> {
        let exe = env::current_exe().wrap_err("Could not resolve current executable path")?;
        Self::new(APP_USER_MODEL_ID, DISPLAY_NAME, exe, LAUNCH_ARGUMENTS)
    }

    /// Build a validated shell identity for an explicit executable path.
    ///
    /// # Errors
    ///
    /// Returns an error if the ID, display name, or executable path is empty or invalid.
    pub fn new(
        app_user_model_id: impl Into<String>,
        display_name: impl Into<String>,
        executable_path: PathBuf,
        launch_arguments: impl Into<String>,
    ) -> eyre::Result<Self> {
        let app_user_model_id = app_user_model_id.into();
        let display_name = display_name.into();
        let launch_arguments = launch_arguments.into().trim().to_owned();
        ensure!(
            !app_user_model_id.is_empty()
                && app_user_model_id.len() <= 128
                && !app_user_model_id.chars().any(char::is_whitespace),
            "AppUserModelID must be non-empty, <= 128 characters, and contain no whitespace"
        );
        ensure!(
            !display_name.trim().is_empty(),
            "Shell display name must be non-empty"
        );
        ensure!(
            !executable_path.as_os_str().is_empty(),
            "Shell executable path must be non-empty"
        );
        Ok(Self {
            app_user_model_id,
            display_name,
            executable_path,
            launch_arguments,
        })
    }

    #[must_use]
    pub fn app_user_model_id(&self) -> &str {
        &self.app_user_model_id
    }

    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    #[must_use]
    pub fn executable_path(&self) -> &Path {
        &self.executable_path
    }

    #[must_use]
    pub fn launch_arguments(&self) -> &str {
        &self.launch_arguments
    }

    /// Quoted command line stored in `PKEY_AppUserModel_RelaunchCommand`.
    #[must_use]
    pub fn relaunch_command(&self) -> String {
        if self.launch_arguments.is_empty() {
            format!("\"{}\"", self.executable_path.display())
        } else {
            format!(
                "\"{}\" {}",
                self.executable_path.display(),
                self.launch_arguments
            )
        }
    }

    /// Icon resource string (`<exe>,0`) stored in `PKEY_AppUserModel_RelaunchIconResource`.
    #[must_use]
    pub fn relaunch_icon_resource(&self) -> String {
        format!("{},0", self.executable_path.display())
    }

    /// Apply `RelaunchCommand`, `RelaunchDisplayNameResource`, `RelaunchIconResource`, and
    /// `AppUserModel.ID` to an `eframe` window's live Win32 `HWND`.
    ///
    /// # Errors
    ///
    /// Returns an error if the creation context does not expose a Win32 handle or the Shell
    /// property store rejects the values.
    #[cfg(windows)]
    pub fn apply_to_creation_context(
        &self,
        cc: &eframe::CreationContext<'_>,
    ) -> eyre::Result<WindowShellIdentityGuard> {
        use raw_window_handle::HasWindowHandle as _;
        use raw_window_handle::RawWindowHandle;
        use std::ffi::c_void;

        let RawWindowHandle::Win32(window) = cc.window_handle()?.as_raw() else {
            eyre::bail!("Expected a Win32 window handle");
        };
        let hwnd = HWND(window.hwnd.get() as *mut c_void);
        self.apply_to_hwnd(hwnd)
    }

    /// Apply window-level shell properties in Microsoft's required order: relaunch properties first,
    /// followed by `PKEY_AppUserModel_ID` last so Taskbar snapshots the complete set together.
    ///
    /// # Errors
    ///
    /// Returns an error if `SHGetPropertyStoreForWindow` or any `SetValue` call fails.
    #[cfg(windows)]
    pub fn apply_to_hwnd(&self, hwnd: HWND) -> eyre::Result<WindowShellIdentityGuard> {
        use super::propvariant_from_str;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchCommand;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchDisplayNameResource;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchIconResource;
        use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
        use windows::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;

        // SAFETY: `hwnd` is a live Win32 window handle owned by this process.
        let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(hwnd) }
            .wrap_err("SHGetPropertyStoreForWindow failed")?;

        let relaunch_command = propvariant_from_str(&self.relaunch_command())?;
        let display_name = propvariant_from_str(&self.display_name)?;
        let icon_resource = propvariant_from_str(&self.relaunch_icon_resource())?;
        let app_id = propvariant_from_str(&self.app_user_model_id)?;

        // SAFETY: `store` is valid and `relaunch_command` is a valid `VT_LPWSTR` `PROPVARIANT`.
        unsafe {
            store.SetValue(
                &PKEY_AppUserModel_RelaunchCommand,
                &raw const relaunch_command,
            )
        }
        .wrap_err("Failed setting PKEY_AppUserModel_RelaunchCommand")?;
        // SAFETY: `store` is valid and `display_name` is a valid `VT_LPWSTR` `PROPVARIANT`.
        unsafe {
            store.SetValue(
                &PKEY_AppUserModel_RelaunchDisplayNameResource,
                &raw const display_name,
            )
        }
        .wrap_err("Failed setting PKEY_AppUserModel_RelaunchDisplayNameResource")?;
        // SAFETY: `store` is valid and `icon_resource` is a valid `VT_LPWSTR` `PROPVARIANT`.
        unsafe {
            store.SetValue(
                &PKEY_AppUserModel_RelaunchIconResource,
                &raw const icon_resource,
            )
        }
        .wrap_err("Failed setting PKEY_AppUserModel_RelaunchIconResource")?;
        // Set `PKEY_AppUserModel_ID` last per Microsoft Learn so Explorer snapshots all relaunch fields.
        // SAFETY: `store` is valid and `app_id` is a valid `VT_LPWSTR` `PROPVARIANT`.
        unsafe { store.SetValue(&PKEY_AppUserModel_ID, &raw const app_id) }
            .wrap_err("Failed setting PKEY_AppUserModel_ID")?;

        Ok(WindowShellIdentityGuard::new(hwnd.0 as isize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_relaunch_command_and_icon_resource() -> eyre::Result<()> {
        let identity = ShellIdentity::new(
            APP_USER_MODEL_ID,
            DISPLAY_NAME,
            PathBuf::from(r"C:\Program Files\Teamy Rust CLI\teamy-rust-cli.exe"),
            LAUNCH_ARGUMENTS,
        )?;
        assert_eq!(
            identity.relaunch_command(),
            r#""C:\Program Files\Teamy Rust CLI\teamy-rust-cli.exe" gui"#
        );
        assert_eq!(
            identity.relaunch_icon_resource(),
            r"C:\Program Files\Teamy Rust CLI\teamy-rust-cli.exe,0"
        );
        Ok(())
    }

    #[test]
    fn rejects_invalid_app_user_model_id() {
        let _error = ShellIdentity::new(
            "TeamDman Teamy Rust CLI",
            DISPLAY_NAME,
            PathBuf::from(r"C:\bin\teamy-rust-cli.exe"),
            LAUNCH_ARGUMENTS,
        )
        .expect_err("AppUserModelID with whitespace must be rejected");
    }

    #[cfg(windows)]
    #[test]
    fn window_property_store_round_trips_and_clears_on_hidden_window() -> eyre::Result<()> {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchCommand;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchDisplayNameResource;
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchIconResource;
        use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
        use windows::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;
        use windows::Win32::UI::WindowsAndMessaging::CreateWindowExW;
        use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;
        use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;
        use windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE;
        use windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE;
        use windows::core::BSTR;
        use windows::core::w;

        struct HiddenWindow(HWND);
        impl Drop for HiddenWindow {
            fn drop(&mut self) {
                // SAFETY: Destroys the hidden message-only test window created below.
                let _ = unsafe { DestroyWindow(self.0) };
            }
        }

        // SAFETY: Creates an invisible message-only window (`HWND_MESSAGE`) using standard `STATIC` class.
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!("teamy-rust-cli-shell-test"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        }?;
        let _window = HiddenWindow(hwnd);

        let identity = ShellIdentity::new(
            APP_USER_MODEL_ID,
            DISPLAY_NAME,
            PathBuf::from(r"C:\bin\teamy-rust-cli.exe"),
            LAUNCH_ARGUMENTS,
        )?;
        let mut guard = identity.apply_to_hwnd(hwnd)?;

        // SAFETY: Queries the live hidden window's property store.
        let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(hwnd) }?;
        let read_str = |key| -> eyre::Result<String> {
            // SAFETY: `store` and `key` are valid.
            let prop = unsafe { store.GetValue(key) }?;
            Ok(BSTR::try_from(&prop)?.to_string())
        };
        assert_eq!(read_str(&PKEY_AppUserModel_ID)?, APP_USER_MODEL_ID);
        assert_eq!(
            read_str(&PKEY_AppUserModel_RelaunchCommand)?,
            r#""C:\bin\teamy-rust-cli.exe" gui"#
        );
        assert_eq!(
            read_str(&PKEY_AppUserModel_RelaunchDisplayNameResource)?,
            DISPLAY_NAME
        );
        assert_eq!(
            read_str(&PKEY_AppUserModel_RelaunchIconResource)?,
            r"C:\bin\teamy-rust-cli.exe,0"
        );

        guard.clear();
        // SAFETY: `store` is valid while `hwnd` is alive.
        let cleared = unsafe { store.GetValue(&PKEY_AppUserModel_ID) }?;
        assert!(cleared.is_empty());
        Ok(())
    }
}
