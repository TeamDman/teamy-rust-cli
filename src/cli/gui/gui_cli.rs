use crate::cli::gui::install_shortcut::GuiInstallShortcutArgs;
use crate::cli::gui::open::GuiOpenArgs;
use crate::cli::output::CliOutput;
use arbitrary::Arbitrary;
use eyre::Result;
use facet::Facet;
use figue as args;
use teamy_cancellation::CancellationScope;

/// Desktop portal GUI and Windows shell shortcut commands.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
pub struct GuiArgs {
    /// The GUI subcommand to run (defaults to opening the desktop portal window).
    #[facet(args::subcommand)]
    pub command: Option<GuiCommand>,
}

/// GUI subcommands.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[facet(rename_all = "kebab-case")]
#[repr(u8)]
pub enum GuiCommand {
    /// Open the desktop portal shell window.
    Open(GuiOpenArgs),
    /// Install or refresh the per-user Windows Start Menu `.lnk` shortcut with explicit `AppUserModelID`.
    InstallShortcut(GuiInstallShortcutArgs),
}

impl GuiArgs {
    /// # Errors
    ///
    /// Returns an error if the desktop portal window fails to start or shortcut installation fails.
    pub fn invoke(self, cancellation: &CancellationScope) -> Result<CliOutput> {
        match self.command {
            None => GuiOpenArgs::default().invoke(cancellation),
            Some(GuiCommand::Open(args)) => args.invoke(cancellation),
            Some(GuiCommand::InstallShortcut(args)) => args.invoke(),
        }
    }
}
