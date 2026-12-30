use crate::cli::output::CliOutput;
use crate::gui::TemplateRouteArg;
use crate::gui::run_gui;
use arbitrary::Arbitrary;
use eyre::Result;
use facet::Facet;
use figue as args;
use teamy_cancellation::CancellationScope;

/// Open the desktop portal shell window.
#[derive(Facet, Arbitrary, Debug, Default, PartialEq)]
#[facet(rename_all = "kebab-case")]
pub struct GuiOpenArgs {
    /// Initial omnibar route (for example `home`, `my-nav-1/settings`, or `my-nav-2/explorer/alpha-widget`).
    #[facet(args::named)]
    pub route: Option<TemplateRouteArg>,

    /// Enable the Windows system tray icon and minimize to tray when closing the window.
    #[facet(args::named, default)]
    pub tray: bool,
}

impl GuiOpenArgs {
    /// # Errors
    ///
    /// Returns an error if the native desktop window fails to initialize or exits with an error.
    pub fn invoke(self, cancellation: &CancellationScope) -> Result<CliOutput> {
        run_gui(
            self.route.map(TemplateRouteArg::into_route),
            self.tray,
            cancellation.clone(),
        )?;
        Ok(CliOutput::none())
    }
}
