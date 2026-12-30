//! Create or update per-user Windows Start Menu `.lnk` shortcuts with explicit `AppUserModelID`.

use super::SHORTCUT_FILE_NAME;
use super::ShellIdentity;
use super::StartMenuShortcutReport;
use super::refresh_shell_icon_cache;
use eyre::ensure;
#[cfg(windows)]
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Per-user Windows Start Menu shortcut specification bound to a [`ShellIdentity`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StartMenuShortcut {
    identity: ShellIdentity,
    shortcut_path: PathBuf,
}

impl StartMenuShortcut {
    /// Build the default Start Menu shortcut specification for the current executable.
    ///
    /// # Errors
    ///
    /// Returns an error if the current executable or user Start Menu folder cannot be resolved.
    pub fn default_for_current_exe() -> eyre::Result<Self> {
        let identity = ShellIdentity::for_current_exe()?;
        let shortcut_path = Self::user_programs_dir()?.join(SHORTCUT_FILE_NAME);
        Self::new(identity, shortcut_path)
    }

    /// Build a Start Menu shortcut specification targeting an explicit `.lnk` destination.
    ///
    /// # Errors
    ///
    /// Returns an error if `shortcut_path` does not end in `.lnk`.
    pub fn new(identity: ShellIdentity, shortcut_path: PathBuf) -> eyre::Result<Self> {
        ensure!(
            shortcut_path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk")),
            "Start Menu shortcut path must end in .lnk: {}",
            shortcut_path.display()
        );
        Ok(Self {
            identity,
            shortcut_path,
        })
    }

    /// Resolve the current user's Start Menu `Programs` directory (`FOLDERID_Programs`).
    ///
    /// # Errors
    ///
    /// Returns an error on non-Windows platforms or if Windows cannot resolve `FOLDERID_Programs`.
    pub fn user_programs_dir() -> eyre::Result<PathBuf> {
        #[cfg(windows)]
        {
            use eyre::Context as _;
            use windows::Win32::System::Com::CoTaskMemFree;
            use windows::Win32::UI::Shell::FOLDERID_Programs;
            use windows::Win32::UI::Shell::KF_FLAG_DEFAULT;
            use windows::Win32::UI::Shell::SHGetKnownFolderPath;
            use windows::core::PWSTR;

            struct CoTaskMemPwstr(PWSTR);
            impl Drop for CoTaskMemPwstr {
                fn drop(&mut self) {
                    if !self.0.0.is_null() {
                        // SAFETY: `self.0` was allocated by `SHGetKnownFolderPath` via `CoTaskMemAlloc`.
                        unsafe { CoTaskMemFree(Some(self.0.0.cast())) };
                    }
                }
            }

            // SAFETY: `FOLDERID_Programs` is a static known-folder GUID; returned buffer is freed by `CoTaskMemPwstr`.
            let raw = unsafe { SHGetKnownFolderPath(&FOLDERID_Programs, KF_FLAG_DEFAULT, None) }
                .wrap_err("SHGetKnownFolderPath(FOLDERID_Programs) failed")?;
            let owned = CoTaskMemPwstr(raw);
            // SAFETY: `owned.0` is a valid NUL-terminated UTF-16 string until `owned` drops.
            let path = unsafe { owned.0.to_string() }
                .wrap_err("FOLDERID_Programs path was not valid UTF-16")?;
            Ok(PathBuf::from(path))
        }
        #[cfg(not(windows))]
        {
            eyre::bail!("Start Menu shortcuts are only supported on Windows")
        }
    }

    /// Write or update the `.lnk` file on disk and optionally notify Explorer to refresh icons.
    ///
    /// # Errors
    ///
    /// Returns an error if creating parent directories or writing the shell shortcut fails.
    pub fn install(&self, refresh_cache: bool) -> eyre::Result<StartMenuShortcutReport> {
        self.write_lnk(&self.shortcut_path)?;
        if refresh_cache {
            refresh_shell_icon_cache(&[self.identity.executable_path(), &self.shortcut_path]);
        }
        Ok(StartMenuShortcutReport {
            shortcut_path: self.shortcut_path.clone(),
            target_exe: self.identity.executable_path().to_path_buf(),
            launch_arguments: self.identity.launch_arguments().to_owned(),
            app_user_model_id: self.identity.app_user_model_id().to_owned(),
            icon_location: self.identity.relaunch_icon_resource(),
            cache_refreshed: refresh_cache,
        })
    }

    fn write_lnk(&self, path: &Path) -> eyre::Result<()> {
        #[cfg(windows)]
        {
            use super::com_apartment_guard::ComApartmentGuard;
            use super::propvariant_from_str;
            use super::wide_null_path;
            use super::wide_null_str;
            use eyre::Context as _;
            use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
            use windows::Win32::System::Com::CLSCTX_INPROC_SERVER;
            use windows::Win32::System::Com::CoCreateInstance;
            use windows::Win32::System::Com::IPersistFile;
            use windows::Win32::UI::Shell::IShellLinkW;
            use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
            use windows::Win32::UI::Shell::ShellLink;
            use windows::core::Interface as _;
            use windows::core::PCWSTR;

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).wrap_err_with(|| {
                    format!(
                        "Failed creating shortcut parent directory {}",
                        parent.display()
                    )
                })?;
            }

            let _com = ComApartmentGuard::initialize_sta()?;
            // SAFETY: COM STA is initialized on this thread; `ShellLink` is a standard Windows Shell CLSID.
            let link: IShellLinkW =
                unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
                    .wrap_err("CoCreateInstance(ShellLink) failed")?;

            let target_wide = wide_null_path(self.identity.executable_path());
            // SAFETY: `target_wide` is a live NUL-terminated UTF-16 path.
            unsafe { link.SetPath(PCWSTR(target_wide.as_ptr())) }
                .wrap_err("IShellLinkW::SetPath failed")?;

            if !self.identity.launch_arguments().is_empty() {
                let args_wide = wide_null_str(self.identity.launch_arguments());
                // SAFETY: `args_wide` is a live NUL-terminated UTF-16 argument string.
                unsafe { link.SetArguments(PCWSTR(args_wide.as_ptr())) }
                    .wrap_err("IShellLinkW::SetArguments failed")?;
            }

            if let Some(work_dir) = self.identity.executable_path().parent() {
                let work_dir_wide = wide_null_path(work_dir);
                // SAFETY: `work_dir_wide` is a live NUL-terminated UTF-16 path.
                unsafe { link.SetWorkingDirectory(PCWSTR(work_dir_wide.as_ptr())) }
                    .wrap_err("IShellLinkW::SetWorkingDirectory failed")?;
            }

            // SAFETY: `target_wide` is NUL-terminated UTF-16; icon index 0 selects the primary PE icon group.
            unsafe { link.SetIconLocation(PCWSTR(target_wide.as_ptr()), 0) }
                .wrap_err("IShellLinkW::SetIconLocation failed")?;

            let desc_wide = wide_null_str(self.identity.display_name());
            // SAFETY: `desc_wide` is a live NUL-terminated UTF-16 string.
            unsafe { link.SetDescription(PCWSTR(desc_wide.as_ptr())) }
                .wrap_err("IShellLinkW::SetDescription failed")?;

            let store: IPropertyStore = link
                .cast()
                .wrap_err("QueryInterface(IPropertyStore) on ShellLink failed")?;
            let app_id = propvariant_from_str(self.identity.app_user_model_id())?;
            // SAFETY: `store` and `app_id` are valid for this COM call.
            unsafe { store.SetValue(&PKEY_AppUserModel_ID, &raw const app_id) }
                .wrap_err("Failed setting PKEY_AppUserModel_ID on shortcut")?;
            // SAFETY: Commits staged properties onto the in-memory `ShellLink` prior to `IPersistFile::Save`.
            unsafe { store.Commit() }.wrap_err("IPropertyStore::Commit failed on shortcut")?;

            let persist: IPersistFile = link
                .cast()
                .wrap_err("QueryInterface(IPersistFile) on ShellLink failed")?;
            let shortcut_wide = wide_null_path(path);
            // SAFETY: `shortcut_wide` is a live NUL-terminated UTF-16 destination path.
            unsafe { persist.Save(PCWSTR(shortcut_wide.as_ptr()), true) }
                .wrap_err_with(|| format!("IPersistFile::Save failed for {}", path.display()))?;
            Ok(())
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            eyre::bail!("Start Menu shortcuts are only supported on Windows")
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::windows_shell::APP_USER_MODEL_ID;
    use crate::windows_shell::DISPLAY_NAME;
    use crate::windows_shell::LAUNCH_ARGUMENTS;
    use crate::windows_shell::com_apartment_guard::ComApartmentGuard;
    use crate::windows_shell::wide_null_path;
    use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
    use windows::Win32::System::Com::CLSCTX_INPROC_SERVER;
    use windows::Win32::System::Com::CoCreateInstance;
    use windows::Win32::System::Com::IPersistFile;
    use windows::Win32::System::Com::STGM_READ;
    use windows::Win32::UI::Shell::IShellLinkW;
    use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
    use windows::Win32::UI::Shell::ShellLink;
    use windows::core::BSTR;
    use windows::core::Interface as _;
    use windows::core::PCWSTR;

    #[test]
    fn writes_start_menu_shortcut_with_matching_app_user_model_id_args_and_icon() -> eyre::Result<()>
    {
        let dir = tempfile::tempdir()?;
        let fake_exe = dir.path().join("teamy-rust-cli.exe");
        fs::write(&fake_exe, b"")?;
        let shortcut_path = dir.path().join("Teamy Rust CLI.lnk");

        let identity = ShellIdentity::new(
            APP_USER_MODEL_ID,
            DISPLAY_NAME,
            fake_exe.clone(),
            LAUNCH_ARGUMENTS,
        )?;
        let shortcut = StartMenuShortcut::new(identity, shortcut_path.clone())?;
        let report = shortcut.install(false)?;
        assert_eq!(report.shortcut_path, shortcut_path);
        assert_eq!(report.app_user_model_id, APP_USER_MODEL_ID);
        assert_eq!(report.launch_arguments, LAUNCH_ARGUMENTS);
        assert!(!report.cache_refreshed);
        assert!(shortcut_path.is_file());

        let _com = ComApartmentGuard::initialize_sta()?;
        // SAFETY: COM STA is initialized for loading the test shortcut.
        let loaded: IShellLinkW =
            unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }?;
        let persist: IPersistFile = loaded.cast()?;
        let wide_shortcut = wide_null_path(&shortcut_path);
        // SAFETY: `wide_shortcut` is a live NUL-terminated UTF-16 path.
        unsafe { persist.Load(PCWSTR(wide_shortcut.as_ptr()), STGM_READ) }?;

        let mut args_buf = [0_u16; 260];
        // SAFETY: `args_buf` is a valid writable UTF-16 buffer.
        unsafe { loaded.GetArguments(&mut args_buf) }?;
        let args_len = args_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(args_buf.len());
        assert_eq!(
            String::from_utf16_lossy(&args_buf[..args_len]),
            LAUNCH_ARGUMENTS
        );

        let mut icon_buf = [0_u16; 520];
        let mut icon_index = -1_i32;
        // SAFETY: `icon_buf` and `icon_index` are valid writable buffers.
        unsafe { loaded.GetIconLocation(&mut icon_buf, &raw mut icon_index) }?;
        let icon_len = icon_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(icon_buf.len());
        let icon_path = String::from_utf16_lossy(&icon_buf[..icon_len]);
        assert_eq!(icon_index, 0);
        assert!(
            icon_path.eq_ignore_ascii_case(&fake_exe.display().to_string()),
            "expected icon path {}, got {icon_path}",
            fake_exe.display()
        );

        let store: IPropertyStore = loaded.cast()?;
        // SAFETY: Reads `PKEY_AppUserModel_ID` from the loaded shortcut property store.
        let prop = unsafe { store.GetValue(&PKEY_AppUserModel_ID) }?;
        assert_eq!(BSTR::try_from(&prop)?.to_string(), APP_USER_MODEL_ID);
        Ok(())
    }
}
