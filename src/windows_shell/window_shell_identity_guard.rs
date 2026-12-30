//! RAII cleanup guard for `SHGetPropertyStoreForWindow` shell properties.

#[cfg(windows)]
use std::ffi::c_void;

/// Releases window-level `System.AppUserModel.*` properties before window teardown, as
/// required by Microsoft's `SHGetPropertyStoreForWindow` documentation.
#[derive(Debug, Default)]
pub struct WindowShellIdentityGuard {
    hwnd_bits: Option<isize>,
}

impl WindowShellIdentityGuard {
    #[cfg(windows)]
    pub(super) const fn new(hwnd_bits: isize) -> Self {
        Self {
            hwnd_bits: Some(hwnd_bits),
        }
    }

    /// Clear the window's `System.AppUserModel.*` properties back to `VT_EMPTY`.
    pub fn clear(&mut self) {
        let Some(hwnd_bits) = self.hwnd_bits.take() else {
            return;
        };
        #[cfg(windows)]
        {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
            use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchCommand;
            use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchDisplayNameResource;
            use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_RelaunchIconResource;
            use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
            use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
            use windows::Win32::UI::Shell::PropertiesSystem::SHGetPropertyStoreForWindow;

            let hwnd = HWND(hwnd_bits as *mut c_void);
            // SAFETY: Querying the property store for the tracked HWND; harmless error if already destroyed.
            let Ok(store) = (unsafe { SHGetPropertyStoreForWindow::<IPropertyStore>(hwnd) }) else {
                return;
            };
            let empty = PROPVARIANT::default();
            for key in [
                &PKEY_AppUserModel_ID,
                &PKEY_AppUserModel_RelaunchIconResource,
                &PKEY_AppUserModel_RelaunchDisplayNameResource,
                &PKEY_AppUserModel_RelaunchCommand,
            ] {
                // SAFETY: `store` is valid and `empty` is a `VT_EMPTY` `PROPVARIANT` removing `key`.
                let _ = unsafe { store.SetValue(key, &raw const empty) };
            }
        }
        #[cfg(not(windows))]
        let _ = hwnd_bits;
    }
}

impl Drop for WindowShellIdentityGuard {
    fn drop(&mut self) {
        self.clear();
    }
}
