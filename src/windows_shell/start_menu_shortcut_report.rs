//! Typed report produced after installing or updating the per-user Start Menu shortcut.

use facet::Facet;
use std::path::PathBuf;

/// Outcome of creating or updating the Windows Start Menu `.lnk` shortcut and refreshing the shell icon cache.
#[derive(Clone, Debug, Eq, Facet, PartialEq)]
pub struct StartMenuShortcutReport {
    /// Full path of the written `.lnk` shortcut file.
    pub shortcut_path: PathBuf,
    /// Executable targeted by the shortcut.
    pub target_exe: PathBuf,
    /// Subcommand arguments passed when the shortcut launches the executable.
    pub launch_arguments: String,
    /// `System.AppUserModel.ID` stamped onto the shortcut.
    pub app_user_model_id: String,
    /// Icon resource location configured on the shortcut (`<exe>,0`).
    pub icon_location: String,
    /// Whether Windows Explorer was notified via `SHChangeNotify`.
    pub cache_refreshed: bool,
}
