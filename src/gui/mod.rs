//! Desktop portal shell powered by `cloud_terrastodon_ui_shell`.

pub mod my_nav1_section;
pub mod my_nav2_section;
pub mod template_explorer_node;
pub mod template_icon;
pub mod template_overview_row;
pub mod template_route;
pub mod template_route_arg;
pub mod template_settings_state;
pub mod template_shell_app;
mod template_shell_views;
#[cfg(all(windows, feature = "windows-foundation"))]
pub mod template_tray_bridge;
pub mod template_view_action;
pub mod template_visit_entry;
pub mod window_icon;

use crate::paths::APP_HOME;
use crate::windows_shell;
use cloud_terrastodon_ui_shell::win32_window::DEFAULT_WINDOW_INNER_SIZE;
use cloud_terrastodon_ui_shell::win32_window::MIN_WINDOW_INNER_SIZE;
use cloud_terrastodon_ui_shell::win32_window::clear_eframe_persisted_window_geometry;
#[cfg(windows)]
use eframe::egui::IconData;
use eframe::egui::ViewportBuilder;
use eyre::eyre;
pub use my_nav1_section::MyNav1Section;
pub use my_nav2_section::MyNav2Section;
use teamy_cancellation::CancellationScope;
pub use template_route::TemplateRoute;
pub use template_route_arg::TemplateRouteArg;
pub use template_shell_app::TemplateShellApp;

/// Launch the native `eframe` desktop portal shell window.
///
/// Registers the Windows process `AppUserModelID`, configures physical-pixel window placement
/// persistence under `APP_HOME`, embeds `main_icon` across root and torn-off windows, and wires
/// optional Windows system tray hide/restore behavior.
///
/// # Errors
///
/// Returns an error if `eframe::run_native` fails to initialize or exits with an error.
pub fn run_gui(
    initial_route: Option<TemplateRoute>,
    enable_tray: bool,
    cancellation: CancellationScope,
) -> eyre::Result<()> {
    if let Err(error) = windows_shell::apply_process_app_user_model_id() {
        tracing::warn!(%error, "could not register process AppUserModelID");
    }

    let app_home = APP_HOME.clone();
    let persistence_path = app_home.join("egui_shell_state.ron");
    let viewport = ViewportBuilder::default()
        .with_inner_size(DEFAULT_WINDOW_INNER_SIZE)
        .with_min_inner_size(MIN_WINDOW_INNER_SIZE)
        .with_title(windows_shell::DISPLAY_NAME);
    // Keep eframe from overwriting the executable's `main_icon` PE resource on frame 1.
    #[cfg(windows)]
    let viewport = viewport.with_icon(IconData::default());

    let options = eframe::NativeOptions {
        persist_window: false,
        persistence_path: Some(persistence_path),
        viewport,
        window_builder: Some(Box::new(|builder| {
            clear_eframe_persisted_window_geometry(builder, DEFAULT_WINDOW_INNER_SIZE)
        })),
        ..Default::default()
    };

    eframe::run_native(
        windows_shell::DISPLAY_NAME,
        options,
        Box::new(move |cc| {
            let mut app = TemplateShellApp::new(&app_home, initial_route, cancellation);
            app.initialize_platform(cc, enable_tray);
            Ok(Box::new(app))
        }),
    )
    .map_err(|error| eyre!("desktop GUI exited with error: {error}"))
}
