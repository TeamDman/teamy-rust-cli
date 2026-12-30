//! Optional Windows system tray bridge built on `crate::windows_foundation`.

use crate::windows_foundation::ConsoleState;
use crate::windows_foundation::DesktopSession;
use crate::windows_foundation::TrayAction;
use crate::windows_foundation::native::NativeDesktopBackend;
use crate::windows_foundation::native::TrayEvent;
use crate::windows_foundation::native::TrayEvents;
use std::io;

/// Bridges `windows_foundation`'s `DesktopSession<NativeDesktopBackend>` into the `eframe`
/// desktop shell event loop when `--tray` is requested.
#[derive(Debug)]
pub struct TemplateTrayBridge {
    session: DesktopSession<NativeDesktopBackend>,
    events: TrayEvents,
}

impl TemplateTrayBridge {
    /// Start the Windows tray icon without modifying any inherited console.
    ///
    /// # Errors
    ///
    /// Returns an error if the native tray backend or notification icon fails to initialize.
    pub fn start() -> io::Result<Self> {
        let (backend, events) = NativeDesktopBackend::new(None, 32)?;
        let mut session = DesktopSession::new(backend, ConsoleState::Unavailable);
        session.activate()?;
        Ok(Self { session, events })
    }

    /// Drain pending tray actions without blocking the UI thread.
    pub fn drain_actions(&self, mut on_action: impl FnMut(TrayAction)) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                TrayEvent::Action(action) => on_action(action),
                TrayEvent::Error(message) => {
                    tracing::warn!(%message, "system tray reported an error");
                }
            }
        }
    }

    /// Remove the tray icon and join the native message thread cleanly.
    pub fn shutdown(&mut self) {
        if let Err(error) = self.session.shutdown() {
            tracing::warn!(%error, "failed shutting down system tray cleanly");
        }
    }
}

impl Drop for TemplateTrayBridge {
    fn drop(&mut self) {
        self.shutdown();
    }
}
