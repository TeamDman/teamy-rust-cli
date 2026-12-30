use crate::cli::output::CliOutput;
use crate::windows_shell::StartMenuShortcut;
use arbitrary::Arbitrary;
use eyre::Result;
use facet::Facet;
use figue as args;

/// Install or refresh the per-user Windows Start Menu `.lnk` shortcut with explicit `AppUserModelID`.
#[derive(Facet, Arbitrary, Debug, Default, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct GuiInstallShortcutArgs {
    /// Skip notifying Windows Explorer (`SHChangeNotify`) after writing the shortcut.
    #[facet(args::named, default)]
    pub no_refresh_cache: bool,
}

impl GuiInstallShortcutArgs {
    /// # Errors
    ///
    /// Returns an error on non-Windows platforms or if writing the `.lnk` shortcut fails.
    pub fn invoke(self) -> Result<CliOutput> {
        let report =
            StartMenuShortcut::default_for_current_exe()?.install(!self.no_refresh_cache)?;
        Ok(CliOutput::facet(report))
    }
}
