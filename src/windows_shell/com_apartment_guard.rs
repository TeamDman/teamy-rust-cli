//! RAII single-threaded COM apartment guard for Windows Shell operations.

use eyre::eyre;
use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;
use windows::Win32::System::Com::CoInitializeEx;
use windows::Win32::System::Com::CoUninitialize;
use windows::core::Error;

/// Initializes COM STA on the current thread and uninitializes it on drop when this guard
/// incremented COM's thread reference count.
#[derive(Debug)]
pub(super) struct ComApartmentGuard {
    should_uninitialize: bool,
}

impl ComApartmentGuard {
    pub(super) fn initialize_sta() -> eyre::Result<Self> {
        // SAFETY: Initializes thread-local COM STA state; balanced by `CoUninitialize` in `Drop`.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr.is_ok() {
            return Ok(Self {
                should_uninitialize: true,
            });
        }
        if hr == RPC_E_CHANGED_MODE {
            return Ok(Self {
                should_uninitialize: false,
            });
        }
        Err(eyre!(
            "CoInitializeEx(COINIT_APARTMENTTHREADED) failed: {}",
            Error::from(hr)
        ))
    }
}

impl Drop for ComApartmentGuard {
    fn drop(&mut self) {
        if self.should_uninitialize {
            // SAFETY: Balances the successful `CoInitializeEx` call on this thread.
            unsafe { CoUninitialize() };
        }
    }
}
