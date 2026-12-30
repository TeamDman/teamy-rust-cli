# Teamy Rust CLI


<!-- TODO(template): replace this README with project-specific documentation after copying the template. -->

[![crates.io](https://img.shields.io/crates/v/teamy-rust-cli.svg)](https://crates.io/crates/teamy-rust-cli)
[![license](https://img.shields.io/crates/l/teamy-rust-cli.svg)](https://crates.io/crates/teamy-rust-cli)


<image height="100" src="resources/main.png"/>

Opinionated starting point for building small and medium Rust command line applications.

## What This Template Gives You

This template exists to remove the repeated setup work for a new CLI project. It ships with:

- `figue` + `facet` based argument parsing using Teamy's published forks
- top-level output rendering with `text`, `json`, and `csv` formats
- `--help` and `--version` support, including git repository URL, branch, revision, worktree status, and local-time build timestamp in version output
- structured logging to stderr with optional NDJSON log files
- Windows app resources wired through `build.rs`
- CLI roundtrip fuzz tests
- `init` scaffolding command for creating new Teamy Rust CLI repositories
- PowerShell helpers for running the full quality gate and temporarily supporting the legacy initializer
- cancellation signals and linked execution scopes from `teamy-cancellation`
- optional caller-owned inline terminal, bounded log replay and screen navigation; see [terminal foundation](docs/terminal-foundation.md)
- optional Windows tray and owned-console backend; nothing is activated by default, and the native path still needs manual qualification
- default-enabled `desktop-ui` portal shell powered by `cloud_terrastodon_ui_shell` (`gui`, `gui open [--route <address>] [--tray]`, `gui install-shortcut`) with Omnibar, multi-window/split/grouped tabs, collapsible Main nav, Resource header + zero-margin Resource nav, reflected & hierarchical tree tables (`ShellCheckbox`, `+`/`-` level controls), optional Data nav, History, built-in Light/Dark/Auto Themes, DPI/placement persistence, embedded `main_icon`, and Windows `AppUserModelID` + Start Menu `.lnk` identity (pass `--no-default-features` for CLI-only builds without `eframe`)

## Quick Start

Scaffold the template into another repository:

```powershell
cargo run -- init ../my-new-cli
```

Then update the obvious placeholders in the destination repository:

- package metadata in `Cargo.toml`
- environment variable names in `src/paths/mod.rs`
- repository URL in `src/lib.rs`
- README text and examples

The initializer creates the destination directory if needed, excludes `.git`,
`target`, the template initialization skill, and the legacy `init-other-repo.ps1`
script, and preserves an existing destination `README.md` or `LICENSE`.
Existing generated files are not overwritten unless `--force` is passed:

```powershell
cargo run -- init ../my-existing-cli --force
```

For transition, `init-other-repo.ps1` remains in this repository as a
compatibility entrypoint, but new documentation and automation should use
`teamy-rust-cli init`.

## Example Usage

Inspect the generated CLI surface:

```powershell
cargo run -- --help
```

Show the resolved application home directory:

```powershell
cargo run -- home show
```

Render the same command as JSON:

```powershell
cargo run -- --output-format json home show
```

Show the resolved cache directory:

```powershell
cargo run -- cache show
```

Launch the desktop portal shell (or jump directly to a canonical route):

```powershell
cargo run -- gui
cargo run -- gui open --route my-nav-2/explorer/alpha-widget
cargo run -- gui open --tray
```

Install or refresh the per-user Windows Start Menu `.lnk` shortcut with explicit `AppUserModelID`:

```powershell
cargo run -- gui install-shortcut
```

Build a fast CLI-only binary without `eframe` or `cloud_terrastodon_ui_shell`:

```powershell
cargo build --no-default-features
```

Write structured logs to disk while still logging to stderr:

```powershell
cargo run -- --log-file .\logs home show
```

## Command Output

Commands that return structured data render through a shared top-level output layer.

- Use `--output-format text`, `--output-format json`, or `--output-format csv` to choose the format explicitly.
- If `--output-format` is omitted, the CLI defaults to `text` in an interactive terminal and `json` when stdout is redirected.
- Commands that only perform side effects, such as `open` and `clean`, return no structured stdout payload.

JSON and text output stream to the writer under the invocation's cancellation
scope. CSV currently buffers its rendered document, then uses bounded cancellation-aware
writes. All formats check cancellation while writing and before flushing, keeping
the original cancellation reason and respecting protected scopes. Cancellation
or an output failure can leave a partial document. The published JSON serializer
uses writer checkpoints; it cannot interrupt work between writes. Synchronous
checks cannot interrupt a blocked underlying write or flush.

## Environment Variables

<!-- TODO(template): replace the environment variable names below with project-specific names. -->

The template currently recognizes these environment variables:

- `APP_HOME_DIR`: overrides the resolved application home directory
- `APP_CACHE_DIR`: overrides the platform-derived cache directory
- `RUST_LOG`: provides a tracing filter when `--log-filter` is not supplied

These names are placeholders and should be renamed in the generated project.

## Dependencies and Cancellation

The canonical Rust names alias TeamDman's independent published forks:

- `facet` uses `teamy-facet =0.50.0-rc.11` with `jiff`. Core, Reflect, and Pretty use `0.50.0-rc.9`.
- `facet-csv` and `facet-json` use their `teamy-facet-* =0.50.0-rc.13` packages. Shared Format uses `0.50.0-rc.12`.
- `figue` uses `teamy-figue =6.0.0-rc.10`, with Figue Attrs `6.0.0-rc.7`.
- `teamy-cancellation =0.8.5` supplies matching Figue arguments, cancellation execution scopes, and synchronous I/O checkpoints.

These are forks, not upstream Facet or Figue releases. Each fork package
resolves to one version from crates.io without patches; all interacting types
share Core/Reflect rc.9. Jiff 1 formats build timestamps and log filenames in
the local time zone.
Derive packages retain rc.9 and their shared nongeneric enum metadata.
Cancellation retains its shared scope lifecycle implementation.

The family gives `PathBuf` a borrowed Cow proxy: UTF-8 path values avoid a text
copy, while the proxy holder and generic map keys can still allocate. Low-level
reflection users must replace `OwnedPeek::as_peek()` with `with_peek` callbacks;
invariant and contravariant proxy shapes are rejected.

NDJSON log files use `teamy-tracing =0.3.1` with Facet JSON. Windows resources use
`teamy-embed-resource =0.1.0` with manifest discovery disabled;
`compile_for_everything()` embeds the manifest and icon in binaries, examples,
and tests. These dependencies replace the Serde-backed JSON logger and TOML
manifest discovery. The resolved dependency tree, including all features and
targets, contains no Serde crates. `teamy-tracing` requires Rust 1.96 or newer.

The process owns a shared `CancellationToken` for Ctrl-C and stop-after requests.
Invocation receives a bounded `CancellationScope`; its linked cancellable future
checks cancellation at poll boundaries. Pass that supplied scope into new async
operations, and use its nested scope helpers rather than starting an independent
root. Synchronous work still needs explicit checkpoints or yields. Enable
`teamy-cancellation`'s `deferral` feature for operations that must finish a
submitted mutation and related cleanup in a bounded protected scope. Asynchronous
shutdown owners should use a cooperative scope and retain their required child
work.

## Quality Gate

The template denies Clippy's `unwrap_used`, `expect_used`, and
`disallowed_types` lints. Propagate fallible operations with `?` and add
context where it helps the caller, or handle a missing value explicitly.
Clippy allows `unwrap` and `expect` in test code for fixture assertions.
Figue's custom `DriverResult::unwrap` is not a standard-library unwrap:
it renders help, version and argument errors with their intended exit codes.
In a multi-crate workspace, put the lints under `[workspace.lints.clippy]`
and set `[lints]` with `workspace = true` in each package.


Run the standard validation flow with:

```powershell
./check-all.ps1
```

That script runs formatting, linting, build, and tests

For Tracy profiling, run:

```powershell
./run-profiler.ps1 home show
```

<!-- TODO(template): update the example profiling command above to match the generated project's command surface. -->

## Repository Layout

```text
. # Some files omitted
├── build.rs # Adds exe resources and embeds git repository/build metadata
├── Cargo.toml # Package metadata, dependencies, lint policy
├── check-all.ps1 # Formatting, linting, build, tests
├── init-other-repo.ps1 # Legacy initializer kept temporarily during CLI migration
├── resources # Windows resources used by build.rs
├── src # Rust source code
├── tests # CLI roundtrip fuzz tests
└── update.ps1 # Convenience install helper
```
