use crate::cli::output::CliOutput;
use crate::paths::APP_HOME;
use arbitrary::Arbitrary;
use eyre::Context;
use eyre::Result;
use facet::Facet;

/// Open the home path in the platform file manager.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
pub struct HomeOpenArgs;

impl HomeOpenArgs {
    /// # Errors
    ///
    /// This function will return an error if the home directory cannot be created
    /// or the file manager cannot be launched.
    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "command invoke methods share the async CLI dispatch shape"
    )]
    pub async fn invoke(self) -> Result<CliOutput> {
        APP_HOME.ensure_dir()?;
        open::that_detached(APP_HOME.0.as_path())
            .wrap_err_with(|| format!("Failed to open {} in file manager", APP_HOME.0.display()))?;
        Ok(CliOutput::none())
    }
}
