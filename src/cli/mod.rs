pub mod cache;
pub mod facet_shape;
pub mod global_args;
#[cfg(feature = "desktop-ui")]
pub mod gui;
pub mod home;
pub mod init;
pub mod output;

use crate::cli::cache::CacheArgs;
use crate::cli::global_args::GlobalArgs;
#[cfg(feature = "desktop-ui")]
use crate::cli::gui::GuiArgs;
use crate::cli::home::HomeArgs;
use crate::cli::init::InitArgs;
use crate::cli::output::CliOutput;
use arbitrary::Arbitrary;
use eyre::Context;
use facet::Facet;
use figue::FigueBuiltins;
use figue::{self as args};
use teamy_cancellation::CancellationScope;
use tokio::runtime::Builder;

/// A demonstration command line utility.
///
/// TODO(template): replace this top-level CLI description with the generated project's real behavior.
///
/// Environment variables:
/// TODO(template): replace the environment variable names below with project-specific names.
/// - `APP_HOME_DIR` overrides the resolved application home directory.
/// - `APP_CACHE_DIR` overrides the resolved cache directory.
/// - `RUST_LOG` provides a tracing filter when `--log-filter` is omitted.
#[derive(Facet, Arbitrary, Debug)]
pub struct Cli {
    /// Global arguments (`debug`, `log_filter`, `log_file`).
    #[facet(flatten)]
    pub global_args: GlobalArgs,

    /// Standard CLI options (help, version, completions).
    #[facet(flatten)]
    #[arbitrary(default)]
    pub builtins: FigueBuiltins,

    /// The command to run.
    #[facet(args::subcommand)]
    pub command: Command,
}

impl Cli {
    /// # Errors
    ///
    /// This function will return an error if the tokio runtime cannot be built or if the command fails.
    pub fn invoke(self, cancellation: &CancellationScope) -> eyre::Result<CliOutput> {
        #[cfg(feature = "desktop-ui")]
        if let Command::Gui(args) = self.command {
            return args.invoke(cancellation);
        }
        let runtime = Builder::new_multi_thread()
            .enable_all()
            .build()
            .wrap_err("Failed to build tokio runtime")?;
        runtime.block_on(cancellation.cancellable_scope(|cancellation| async move {
            self.command.invoke(&cancellation).await
        }))
    }
}

/// A demonstration command line utility.
///
/// TODO(template): replace these example command groups with the generated project's actual command surface.
#[derive(Facet, Arbitrary, Debug, PartialEq)]
#[repr(u8)]
pub enum Command {
    /// Cache-related commands.
    Cache(CacheArgs),
    /// Desktop portal GUI and Windows shell shortcut commands.
    #[cfg(feature = "desktop-ui")]
    Gui(GuiArgs),
    /// Home-related commands.
    Home(HomeArgs),
    /// Scaffold a new Teamy Rust CLI repository.
    Init(InitArgs),
}

impl Command {
    /// # Errors
    ///
    /// This function will return an error if the subcommand fails.
    pub async fn invoke(self, cancellation: &CancellationScope) -> eyre::Result<CliOutput> {
        #[cfg(not(feature = "desktop-ui"))]
        let _ = cancellation;
        match self {
            Command::Cache(args) => args.invoke().await,
            #[cfg(feature = "desktop-ui")]
            Command::Gui(args) => args.invoke(cancellation),
            Command::Home(args) => args.invoke().await,
            Command::Init(args) => args.invoke().await,
        }
    }
}
