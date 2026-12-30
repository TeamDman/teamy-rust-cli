use crate::cli::output::CliOutput;
use crate::paths::CACHE_DIR;
use arbitrary::Arbitrary;
use eyre::Context;
use eyre::Result;
use facet::Facet;
use std::fs;

/// Open the cache path in the platform file manager.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
pub struct CacheOpenArgs;

impl CacheOpenArgs {
    /// # Errors
    ///
    /// This function will return an error if the cache directory cannot be created
    /// or the file manager cannot be launched.
    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "command invoke methods share the async CLI dispatch shape"
    )]
    pub async fn invoke(self) -> Result<CliOutput> {
        fs::create_dir_all(CACHE_DIR.0.as_path())?;
        open::that_detached(CACHE_DIR.0.as_path()).wrap_err_with(|| {
            format!("Failed to open {} in file manager", CACHE_DIR.0.display())
        })?;
        Ok(CliOutput::none())
    }
}
