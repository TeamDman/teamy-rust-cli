//! `PortalShellHost` desktop template application powered by `cloud_terrastodon_ui_shell`.

use super::my_nav1_section::MyNav1Section;
use super::my_nav2_section::MyNav2Section;
use super::template_explorer_node::TemplateExplorerNode;
use super::template_icon::TemplateIcon;
use super::template_overview_row::TemplateOverviewRow;
use super::template_route::TemplateRoute;
use super::template_settings_state::TemplateSettingsState;
use super::template_shell_views;
#[cfg(all(windows, feature = "windows-foundation"))]
use super::template_tray_bridge::TemplateTrayBridge;
use super::template_view_action::TemplateViewAction;
use super::template_visit_entry::TemplateVisitEntry;
use super::window_icon;
#[cfg(windows)]
use crate::windows_shell::ShellIdentity;
#[cfg(windows)]
use crate::windows_shell::WindowShellIdentityGuard;
use cloud_terrastodon_ui_shell::cross_window_tab_drag::CrossWindowTabDrag;
use cloud_terrastodon_ui_shell::portal_pane_id::PortalPaneId;
use cloud_terrastodon_ui_shell::portal_shell::PortalShell;
use cloud_terrastodon_ui_shell::portal_shell_host::PortalShellHost;
use cloud_terrastodon_ui_shell::portal_tab_id::PortalTabId;
use cloud_terrastodon_ui_shell::portal_tabs::PortalTabs;
use cloud_terrastodon_ui_shell::portal_typography;
use cloud_terrastodon_ui_shell::portal_window_id::PortalWindowId;
use cloud_terrastodon_ui_shell::shell_icon::ShellIcon;
use cloud_terrastodon_ui_shell::shell_nav_item::ShellNavItem;
use cloud_terrastodon_ui_shell::shell_navigation_tile::navigation_tile;
use cloud_terrastodon_ui_shell::shell_omnibar_resolution::ShellOmnibarResolution;
use cloud_terrastodon_ui_shell::shell_resource_header::ShellResourceHeader;
use cloud_terrastodon_ui_shell::shell_tab_open::ShellTabOpen;
use cloud_terrastodon_ui_shell::shell_theme_resource::ShellThemeResource;
use cloud_terrastodon_ui_shell::shell_theme_section::ShellThemeSection;
use cloud_terrastodon_ui_shell::shell_theme_store::ShellThemeStore;
use cloud_terrastodon_ui_shell::shell_theme_views::show_theme_resource_nav;
use cloud_terrastodon_ui_shell::shell_theme_views::show_theme_resource_view;
use cloud_terrastodon_ui_shell::shell_theme_views::show_themes_inventory_view;
use cloud_terrastodon_ui_shell::shell_theme_views::theme_resource_header;
use cloud_terrastodon_ui_shell::sidebar_state::SidebarState;
use cloud_terrastodon_ui_shell::win32_window::MIN_WINDOW_INNER_SIZE;
use cloud_terrastodon_ui_shell::window_placement::WindowPlacement;
use cloud_terrastodon_ui_shell::window_placement_tracker::WindowPlacementTracker;
#[cfg(windows)]
use cloud_terrastodon_ui_shell::windows_focus_sync::WindowsFocusSync;
use eframe::App;
use eframe::CreationContext;
use eframe::Frame;
use eframe::egui::Context;
use eframe::egui::Frame as EguiFrame;
use eframe::egui::Id;
use eframe::egui::Margin;
use eframe::egui::RawInput;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::ViewportCommand;
use eframe::egui::ViewportId;
use eframe::glow;
use jiff::Timestamp;
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::mem;
use std::path::Path;
use std::time::Duration;
use std::time::Instant;
use teamy_cancellation::CancellationListener;
use teamy_cancellation::CancellationScope;

/// Desktop portal template application implementing [`PortalShellHost`] and [`eframe::App`].
///
/// TODO(template): rename and replace placeholder state with your application's real domain state.
pub struct TemplateShellApp {
    tabs: PortalTabs<TemplateRoute>,
    cross_window_drag: Option<CrossWindowTabDrag>,
    overview_rows: Vec<TemplateOverviewRow>,
    overview_checked: HashMap<Id, bool>,
    explorer_nodes: Vec<TemplateExplorerNode>,
    explorer_checked: HashMap<Id, bool>,
    explorer_data_nav: SidebarState,
    settings: TemplateSettingsState,
    visit_history: Vec<TemplateVisitEntry>,
    last_recorded_visit: Option<(PortalTabId, TemplateRoute)>,
    pending_actions: Vec<TemplateViewAction>,
    window_placement: WindowPlacementTracker,
    #[cfg(windows)]
    windows_focus_sync: WindowsFocusSync,
    #[cfg(windows)]
    shell_identity_guard: Option<WindowShellIdentityGuard>,
    #[cfg(all(windows, feature = "windows-foundation"))]
    tray: Option<TemplateTrayBridge>,
    exiting: bool,
    cancellation: CancellationScope,
    cancellation_listener: Option<CancellationListener>,
    ctx: Option<Context>,
}

impl fmt::Debug for TemplateShellApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TemplateShellApp")
            .field("active_route", self.tabs.active())
            .field("overview_rows", &self.overview_rows.len())
            .field("explorer_nodes", &self.explorer_nodes.len())
            .field("visits", &self.visit_history.len())
            .field("listener_registered", &self.cancellation_listener.is_some())
            .finish_non_exhaustive()
    }
}

impl TemplateShellApp {
    /// Construct a new template shell application using `placement_dir` for physical window placement.
    #[must_use]
    pub fn new(
        placement_dir: &Path,
        initial_route: Option<TemplateRoute>,
        cancellation: CancellationScope,
    ) -> Self {
        let mut tabs = PortalTabs::default();
        if let Some(route) = initial_route
            && route != TemplateRoute::Home
        {
            tabs.navigate_current(route);
        }
        let placement_path = WindowPlacement::path_in(placement_dir);
        let mut app = Self {
            tabs,
            cross_window_drag: None,
            overview_rows: TemplateOverviewRow::sample_rows(),
            overview_checked: HashMap::new(),
            explorer_nodes: TemplateExplorerNode::sample_nodes(),
            explorer_checked: HashMap::new(),
            explorer_data_nav: SidebarState::expanded(),
            settings: TemplateSettingsState::default(),
            visit_history: Vec::new(),
            last_recorded_visit: None,
            pending_actions: Vec::new(),
            window_placement: WindowPlacementTracker::new(placement_path, MIN_WINDOW_INNER_SIZE),
            #[cfg(windows)]
            windows_focus_sync: WindowsFocusSync::default(),
            #[cfg(windows)]
            shell_identity_guard: None,
            #[cfg(all(windows, feature = "windows-foundation"))]
            tray: None,
            exiting: false,
            cancellation,
            cancellation_listener: None,
            ctx: None,
        };
        app.record_active_visit();
        app
    }

    /// Initialize bundled typography, window icons, Windows shell identity, DPI/placement guards,
    /// focus sync, cancellation wakeup, and optional Windows system tray integration.
    pub fn initialize_platform(&mut self, cc: &CreationContext<'_>, enable_tray: bool) {
        self.ctx = Some(cc.egui_ctx.clone());
        cc.egui_ctx
            .set_fonts(portal_typography::build_font_definitions());
        if let Err(error) = window_icon::apply(cc) {
            tracing::warn!(%error, "could not apply embedded window icon");
        }
        #[cfg(windows)]
        {
            match ShellIdentity::for_current_exe()
                .and_then(|identity| identity.apply_to_creation_context(cc))
            {
                Ok(guard) => self.shell_identity_guard = Some(guard),
                Err(error) => {
                    tracing::warn!(%error, "could not apply Windows shell window identity");
                }
            }
            self.windows_focus_sync = WindowsFocusSync::from_creation_context(cc);
        };
        self.window_placement.initialize(cc);
        let repaint_ctx = cc.egui_ctx.clone();
        self.cancellation_listener = Some(self.cancellation.register_listener(move |_| {
            repaint_ctx.request_repaint();
        }));
        self.initialize_tray(enable_tray);
    }

    #[cfg(all(windows, feature = "windows-foundation"))]
    fn initialize_tray(&mut self, enable_tray: bool) {
        if !enable_tray {
            return;
        }
        match TemplateTrayBridge::start() {
            Ok(bridge) => self.tray = Some(bridge),
            Err(error) => {
                tracing::warn!(%error, "could not activate Windows system tray");
            }
        }
    }

    #[cfg(not(all(windows, feature = "windows-foundation")))]
    fn initialize_tray(&mut self, _enable_tray: bool) {}

    #[cfg(all(windows, feature = "windows-foundation"))]
    fn poll_tray(&mut self, ctx: &Context) {
        use crate::windows_foundation::TrayAction;

        let Some(tray) = self.tray.as_ref() else {
            return;
        };
        let mut actions = Vec::new();
        tray.drain_actions(|action| actions.push(action));
        for action in actions {
            match action {
                TrayAction::Show => {
                    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
                }
                TrayAction::Hide => {
                    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Visible(false));
                }
                TrayAction::Exit => {
                    self.exiting = true;
                    ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
                }
            }
        }
        if !self.exiting {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    #[cfg(not(all(windows, feature = "windows-foundation")))]
    fn poll_tray(&mut self, _ctx: &Context) {
        let _ = Duration::ZERO;
    }

    fn handle_close_request(&self, ctx: &Context) {
        #[cfg(all(windows, feature = "windows-foundation"))]
        {
            if self.tray.is_none() || self.exiting || self.cancellation.is_cancelled() {
                return;
            }
            if ctx.input(|input| input.viewport().close_requested()) {
                ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::CancelClose);
                ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Visible(false));
            }
        }
        #[cfg(not(all(windows, feature = "windows-foundation")))]
        let _ = ctx;
    }

    fn record_active_visit(&mut self) {
        let tab = self.tabs.active_id();
        let route = self.tabs.active().clone();
        if route == TemplateRoute::History {
            return;
        }
        if self.last_recorded_visit.as_ref() == Some(&(tab, route.clone())) {
            return;
        }
        let title = self.route_title(Some(tab), &route).into_owned();
        self.last_recorded_visit = Some((tab, route.clone()));
        self.visit_history.push(TemplateVisitEntry {
            route,
            title,
            visited_at: Timestamp::now(),
        });
    }

    fn apply_pending_actions(&mut self, ui: &mut Ui) {
        let actions = mem::take(&mut self.pending_actions);
        for action in actions {
            match action {
                TemplateViewAction::Open(open) => {
                    let _ = self.apply_tab_open(ui, open);
                }
                TemplateViewAction::MarkSelectedOverviewStatus(status) => {
                    for row in &mut self.overview_rows {
                        let id = template_shell_views::overview_row_id(row);
                        if self.overview_checked.get(&id) == Some(&true) {
                            status.clone_into(&mut row.status);
                        }
                    }
                    self.overview_checked.clear();
                }
                TemplateViewAction::ClearOverviewSelection => {
                    self.overview_checked.clear();
                }
                TemplateViewAction::ClearVisitHistory => {
                    self.visit_history.clear();
                    self.last_recorded_visit = None;
                }
                TemplateViewAction::RefreshSampleData => {
                    self.overview_rows = TemplateOverviewRow::sample_rows();
                    self.explorer_nodes = TemplateExplorerNode::sample_nodes();
                }
            }
        }
    }

    fn show_my_nav1_resource_nav(
        &mut self,
        ui: &mut Ui,
        pane: PortalPaneId,
        active_section: MyNav1Section,
    ) -> Option<ShellTabOpen<TemplateRoute>> {
        let mut sidebar = self.tabs.pane_resource_navigation(pane);
        let canvas_fill = ShellThemeResource::active(ui).palette.canvas_color();
        let open = sidebar.show_resource(
            ui,
            "my nav 1 navigation",
            172.0,
            EguiFrame::new().fill(canvas_fill),
            |ui, show_labels| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let mut destination = None;
                for section in MyNav1Section::ALL {
                    let icon = match section {
                        MyNav1Section::Overview => TemplateIcon::Overview,
                        MyNav1Section::Settings => TemplateIcon::Settings,
                    };
                    if let Some(next) = navigation_tile(
                        ui,
                        section.label(),
                        icon.into_shell_icon(),
                        active_section == section,
                        show_labels,
                        || TemplateRoute::MyNav1(section),
                    ) {
                        destination = Some(next);
                    }
                }
                destination
            },
        );
        self.tabs.set_pane_resource_navigation(pane, sidebar);
        open
    }

    fn show_my_nav2_resource_nav(
        &mut self,
        ui: &mut Ui,
        pane: PortalPaneId,
        active_section: &MyNav2Section,
    ) -> Option<ShellTabOpen<TemplateRoute>> {
        let mut sidebar = self.tabs.pane_resource_navigation(pane);
        let canvas_fill = ShellThemeResource::active(ui).palette.canvas_color();
        let open = sidebar.show_resource(
            ui,
            "my nav 2 navigation",
            172.0,
            EguiFrame::new().fill(canvas_fill),
            |ui, show_labels| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let mut destination = None;
                if let Some(next) = navigation_tile(
                    ui,
                    "Overview",
                    TemplateIcon::Overview.into_shell_icon(),
                    active_section.is_overview(),
                    show_labels,
                    || TemplateRoute::MyNav2(MyNav2Section::Overview),
                ) {
                    destination = Some(next);
                }
                if let Some(next) = navigation_tile(
                    ui,
                    "Explorer",
                    TemplateIcon::Explorer.into_shell_icon(),
                    active_section.is_explorer(),
                    show_labels,
                    || {
                        TemplateRoute::MyNav2(MyNav2Section::Explorer {
                            selected_item: None,
                        })
                    },
                ) {
                    destination = Some(next);
                }
                destination
            },
        );
        self.tabs.set_pane_resource_navigation(pane, sidebar);
        open
    }
}

impl App for TemplateShellApp {
    fn raw_input_hook(&mut self, ctx: &Context, raw_input: &mut RawInput) {
        #[cfg(windows)]
        self.windows_focus_sync.sync(ctx, raw_input);
        #[cfg(not(windows))]
        let _ = (ctx, raw_input);
    }

    fn logic(&mut self, ctx: &Context, _frame: &mut Frame) {
        self.ctx = Some(ctx.clone());
        self.poll_tray(ctx);
        if self.cancellation.is_cancelled() {
            self.exiting = true;
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
            return;
        }
        self.handle_close_request(ctx);
        self.window_placement.sync_placement(ctx, Instant::now());
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let ctx = ui.ctx().clone();
        self.ctx = Some(ctx.clone());
        self.window_placement.sync_frame(&ctx, Instant::now());
        PortalShell::draw(self, ui);
        self.apply_pending_actions(ui);
    }

    fn on_exit(&mut self, _gl: Option<&glow::Context>) {
        #[cfg(all(windows, feature = "windows-foundation"))]
        if let Some(mut tray) = self.tray.take() {
            tray.shutdown();
        }
        #[cfg(windows)]
        if let Some(mut guard) = self.shell_identity_guard.take() {
            guard.clear();
        }
        self.window_placement.flush_on_exit();
    }
}

impl PortalShellHost<TemplateRoute> for TemplateShellApp {
    fn tabs(&self) -> &PortalTabs<TemplateRoute> {
        &self.tabs
    }

    fn tabs_mut(&mut self) -> &mut PortalTabs<TemplateRoute> {
        &mut self.tabs
    }

    fn cross_window_drag(&self) -> Option<&CrossWindowTabDrag> {
        self.cross_window_drag.as_ref()
    }

    fn cross_window_drag_mut(&mut self) -> &mut Option<CrossWindowTabDrag> {
        &mut self.cross_window_drag
    }

    #[expect(
        clippy::unnecessary_literal_bound,
        reason = "PortalShellHost trait signature returns &str"
    )]
    fn app_title(&self) -> &str {
        // TODO(template): replace with the generated application's window title.
        "Teamy Rust CLI"
    }

    fn route_title<'a>(
        &'a self,
        _tab: Option<PortalTabId>,
        route: &'a TemplateRoute,
    ) -> Cow<'a, str> {
        match route {
            TemplateRoute::Home => Cow::Borrowed("Home"),
            TemplateRoute::MyNav1(MyNav1Section::Overview) => Cow::Borrowed("My Nav 1"),
            TemplateRoute::MyNav1(MyNav1Section::Settings) => Cow::Borrowed("My Nav 1 · Settings"),
            TemplateRoute::MyNav2(MyNav2Section::Overview) => Cow::Borrowed("My Nav 2"),
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }) => Cow::Borrowed("My Nav 2 · Explorer"),
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: Some(item),
            }) => {
                if let Some(node) = self.explorer_nodes.iter().find(|n| n.key == *item) {
                    Cow::Owned(node.name.clone())
                } else {
                    Cow::Borrowed(item.as_str())
                }
            }
            TemplateRoute::History => Cow::Borrowed("History"),
            TemplateRoute::Themes => Cow::Borrowed("Themes"),
            TemplateRoute::Theme { theme_id, .. } => {
                if let Some(ctx) = &self.ctx
                    && let Some(theme) = ShellThemeStore::cached(ctx).get(theme_id)
                {
                    return Cow::Owned(theme.name.clone());
                }
                Cow::Borrowed(theme_id.as_str())
            }
        }
    }

    fn route_breadcrumb_title<'a>(
        &'a self,
        tab: Option<PortalTabId>,
        route: &'a TemplateRoute,
    ) -> Cow<'a, str> {
        match route {
            TemplateRoute::MyNav1(MyNav1Section::Settings) => Cow::Borrowed("Settings"),
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }) => Cow::Borrowed("Explorer"),
            TemplateRoute::Theme { section, .. } if *section != ShellThemeSection::Overview => {
                Cow::Borrowed(section.label())
            }
            other => self.route_title(tab, other),
        }
    }

    fn route_icon(&self, _tab: Option<PortalTabId>, route: &TemplateRoute) -> ShellIcon {
        match route {
            TemplateRoute::Home => TemplateIcon::Home.into_shell_icon(),
            TemplateRoute::MyNav1(MyNav1Section::Overview) => {
                TemplateIcon::MyNav1.into_shell_icon()
            }
            TemplateRoute::MyNav1(MyNav1Section::Settings) => {
                TemplateIcon::Settings.into_shell_icon()
            }
            TemplateRoute::MyNav2(MyNav2Section::Overview) => {
                TemplateIcon::MyNav2.into_shell_icon()
            }
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }) => TemplateIcon::Explorer.into_shell_icon(),
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: Some(_),
            }) => TemplateIcon::Item.into_shell_icon(),
            TemplateRoute::History => TemplateIcon::History.into_shell_icon(),
            TemplateRoute::Themes | TemplateRoute::Theme { .. } => {
                TemplateIcon::Themes.into_shell_icon()
            }
        }
    }

    fn route_hierarchy(&self, route: &TemplateRoute) -> Vec<TemplateRoute> {
        route.hierarchy()
    }

    fn history_route(&self) -> Option<TemplateRoute> {
        Some(TemplateRoute::History)
    }

    fn themes_route(&self) -> Option<TemplateRoute> {
        Some(TemplateRoute::Themes)
    }

    fn resource_header(
        &self,
        _tab: PortalTabId,
        route: &TemplateRoute,
    ) -> Option<ShellResourceHeader<TemplateRoute>> {
        match route {
            TemplateRoute::MyNav1(section) => Some(
                ShellResourceHeader::new(
                    TemplateIcon::MyNav1.into_shell_icon(),
                    "My Nav 1",
                    "Placeholder Resource",
                )
                .with_parent("Home", TemplateRoute::Home)
                .with_metadata([
                    section.label().to_owned(),
                    self.settings.workspace_label.clone(),
                ]),
            ),
            TemplateRoute::MyNav2(section) => {
                let mut metadata = vec![
                    section.section_label().to_owned(),
                    format!("{} rows", self.overview_rows.len()),
                    format!("{} tree nodes", self.explorer_nodes.len()),
                ];
                if let Some(item) = section.selected_item() {
                    metadata.push(format!("Item: {item}"));
                }
                Some(
                    ShellResourceHeader::new(
                        TemplateIcon::MyNav2.into_shell_icon(),
                        "My Nav 2",
                        "Placeholder Resource",
                    )
                    .with_parent("Home", TemplateRoute::Home)
                    .with_metadata(metadata),
                )
            }
            TemplateRoute::Theme { theme_id, .. } => self
                .ctx
                .as_ref()
                .map(|ctx| theme_resource_header(ctx, theme_id)),
            TemplateRoute::Home | TemplateRoute::History | TemplateRoute::Themes => None,
        }
    }

    fn show_resource_header_actions(
        &mut self,
        ui: &mut Ui,
        _window: PortalWindowId,
        _pane: PortalPaneId,
        _tab: PortalTabId,
        route: &TemplateRoute,
    ) {
        if let TemplateRoute::MyNav2(MyNav2Section::Explorer { .. }) = route {
            let label = if self.settings.show_explorer_data_nav {
                "Hide Data nav"
            } else {
                "Show Data nav"
            };
            if ui.button(label).clicked() {
                self.settings.show_explorer_data_nav = !self.settings.show_explorer_data_nav;
            }
        }
    }

    fn route_address(&self, route: &TemplateRoute) -> String {
        route.canonical_address()
    }

    #[expect(
        clippy::unnecessary_literal_bound,
        reason = "PortalShellHost trait signature returns &str"
    )]
    fn omnibar_hint(&self) -> &str {
        "Open route (home, my-nav-1/overview, my-nav-2/explorer, history, themes)…"
    }

    fn resolve_omnibar(&mut self, query: &str) -> ShellOmnibarResolution<TemplateRoute> {
        let known_items: Vec<&str> = self
            .explorer_nodes
            .iter()
            .filter(|node| !node.is_folder)
            .map(|node| node.key.as_str())
            .collect();
        TemplateRoute::resolve_omnibar(query, &known_items)
    }

    fn can_refresh(&self, _tab: PortalTabId, _route: &TemplateRoute) -> bool {
        true
    }

    fn refresh(&mut self, ui: &mut Ui, _tab: PortalTabId, route: &TemplateRoute) {
        match route {
            TemplateRoute::Themes | TemplateRoute::Theme { .. } => {
                let _ = ShellThemeStore::reload(ui.ctx());
            }
            _ => {
                self.pending_actions
                    .push(TemplateViewAction::RefreshSampleData);
            }
        }
    }

    fn main_nav_items(
        &self,
        _ui: &Ui,
        _window: PortalWindowId,
        pane: PortalPaneId,
    ) -> Vec<ShellNavItem<TemplateRoute>> {
        let active = self
            .tabs
            .iter_in_pane(pane)
            .find_map(|(_, tab, is_active)| is_active.then_some(tab.target()));
        vec![
            ShellNavItem::new(
                "home",
                "Home",
                TemplateIcon::Home.into_shell_icon(),
                TemplateRoute::Home,
                matches!(active, Some(TemplateRoute::Home)),
            ),
            ShellNavItem::new(
                "my-nav-1",
                "My Nav 1",
                TemplateIcon::MyNav1.into_shell_icon(),
                TemplateRoute::MyNav1(MyNav1Section::Overview),
                matches!(active, Some(TemplateRoute::MyNav1(_))),
            ),
            ShellNavItem::new(
                "my-nav-2",
                "My Nav 2",
                TemplateIcon::MyNav2.into_shell_icon(),
                TemplateRoute::MyNav2(MyNav2Section::Overview),
                matches!(active, Some(TemplateRoute::MyNav2(_))),
            ),
            ShellNavItem::new(
                "history",
                "History",
                TemplateIcon::History.into_shell_icon(),
                TemplateRoute::History,
                matches!(active, Some(TemplateRoute::History)),
            ),
            ShellNavItem::new(
                "themes",
                "Themes",
                TemplateIcon::Themes.into_shell_icon(),
                TemplateRoute::Themes,
                matches!(
                    active,
                    Some(TemplateRoute::Themes | TemplateRoute::Theme { .. })
                ),
            ),
        ]
    }

    fn has_resource_nav(&self, route: &TemplateRoute) -> bool {
        matches!(
            route,
            TemplateRoute::MyNav1(_) | TemplateRoute::MyNav2(_) | TemplateRoute::Theme { .. }
        )
    }

    fn show_resource_nav(
        &mut self,
        ui: &mut Ui,
        _window: PortalWindowId,
        pane: PortalPaneId,
        route: &TemplateRoute,
    ) -> Option<ShellTabOpen<TemplateRoute>> {
        match route {
            TemplateRoute::MyNav1(section) => self.show_my_nav1_resource_nav(ui, pane, *section),
            TemplateRoute::MyNav2(section) => self.show_my_nav2_resource_nav(ui, pane, section),
            TemplateRoute::Theme { theme_id, section } => {
                show_theme_resource_nav(ui, &mut self.tabs, pane, theme_id, *section)
            }
            TemplateRoute::Home | TemplateRoute::History | TemplateRoute::Themes => None,
        }
    }

    fn view_margin(&self, route: &TemplateRoute) -> Margin {
        match route {
            TemplateRoute::MyNav2(MyNav2Section::Explorer { .. }) => Margin::ZERO,
            TemplateRoute::Home
            | TemplateRoute::MyNav1(_)
            | TemplateRoute::MyNav2(MyNav2Section::Overview)
            | TemplateRoute::History
            | TemplateRoute::Themes
            | TemplateRoute::Theme { .. } => Margin::symmetric(16, 12),
        }
    }

    fn on_tabs_changed(&mut self) {
        self.record_active_visit();
    }

    fn on_active_context_changed(&mut self) {
        self.record_active_visit();
    }

    fn show_view(
        &mut self,
        ui: &mut Ui,
        window: PortalWindowId,
        _pane: PortalPaneId,
        _tab: PortalTabId,
        route: &TemplateRoute,
    ) {
        self.ctx = Some(ui.ctx().clone());
        let action = match route {
            TemplateRoute::Home => template_shell_views::show_home(
                ui,
                self.overview_rows.len(),
                self.explorer_nodes.len(),
                self.visit_history.len(),
            ),
            TemplateRoute::MyNav1(MyNav1Section::Overview) => {
                template_shell_views::show_my_nav1_overview(ui, &self.settings)
            }
            TemplateRoute::MyNav1(MyNav1Section::Settings) => {
                template_shell_views::show_my_nav1_settings(ui, &mut self.settings);
                None
            }
            TemplateRoute::MyNav2(MyNav2Section::Overview) => {
                template_shell_views::show_my_nav2_overview(
                    ui,
                    &self.overview_rows,
                    &mut self.overview_checked,
                    self.settings.compact_table_rows,
                )
            }
            TemplateRoute::MyNav2(MyNav2Section::Explorer { selected_item }) => {
                template_shell_views::show_my_nav2_explorer(
                    ui,
                    &self.explorer_nodes,
                    selected_item.as_deref(),
                    &mut self.explorer_checked,
                    self.settings.show_explorer_data_nav,
                    &mut self.explorer_data_nav,
                    self.settings.compact_table_rows,
                )
            }
            TemplateRoute::History => {
                template_shell_views::show_history(ui, &self.tabs, &self.visit_history)
            }
            TemplateRoute::Themes => show_themes_inventory_view::<TemplateRoute>(ui, window)
                .map(TemplateViewAction::Open),
            TemplateRoute::Theme { theme_id, section } => {
                show_theme_resource_view::<TemplateRoute>(ui, window, theme_id, *section)
                    .map(TemplateViewAction::Open)
            }
        };
        if let Some(action) = action {
            self.pending_actions.push(action);
        }
    }

    fn show_status_bar_items(
        &mut self,
        ui: &mut Ui,
        _window: PortalWindowId,
        _pane: Option<PortalPaneId>,
    ) {
        let active_theme = ShellThemeResource::active(ui);
        let selected_count = self
            .overview_checked
            .values()
            .filter(|checked| **checked)
            .count();
        ui.monospace(self.tabs.active().canonical_address());
        ui.separator();
        let theme_link = ui.link(format!("Theme: {}", active_theme.name));
        if let Some(open) =
            ShellTabOpen::from_navigation_response(&theme_link, || TemplateRoute::Themes)
        {
            self.pending_actions.push(TemplateViewAction::Open(open));
        }
        if selected_count > 0 {
            ui.separator();
            ui.label(format!("{selected_count} checked"));
        }
        ui.separator();
        ui.weak(format!("{} visits", self.visit_history.len()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cloud_terrastodon_ui_shell::portal_split_side::PortalSplitSide;
    use cloud_terrastodon_ui_shell::shell_theme_id::ShellThemeId;
    use eframe::egui::FullOutput;
    use eframe::egui::Rect;
    use eframe::egui::Shape;
    use eframe::egui::UiBuilder;
    use eframe::egui::pos2;
    use teamy_cancellation::CancellationToken;

    fn texts(output: &FullOutput) -> Vec<String> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    fn render_frame(ctx: &Context, app: &mut TemplateShellApp) -> String {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(1280.0, 800.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            PortalShell::draw(app, ui);
            app.apply_pending_actions(ui);
        });
        let joined = texts(&output).join("\n");
        output.textures_delta.clear();
        joined
    }

    #[test]
    fn headless_portal_shell_renders_home_nav1_and_nav2_overview_with_selection() -> eyre::Result<()>
    {
        let temp = tempfile::tempdir()?;
        let token = CancellationToken::new();
        token.with_scope(|scope| {
            let mut app = TemplateShellApp::new(temp.path(), None, scope.clone());
            let ctx = Context::default();

            let home = render_frame(&ctx, &mut app);
            assert!(home.contains("Welcome to Teamy Rust CLI"), "{home}");
            assert!(home.contains("My Nav 1"), "{home}");
            assert!(home.contains("My Nav 2"), "{home}");
            assert!(home.contains("History"), "{home}");
            assert!(home.contains("Themes"), "{home}");

            let nav_keys: Vec<&str> = app
                .main_nav_items(
                    &Ui::new(
                        ctx.clone(),
                        Id::new("template-main-nav-check"),
                        UiBuilder::new(),
                    ),
                    PortalWindowId::ROOT,
                    app.tabs().active_pane(),
                )
                .into_iter()
                .map(|item| {
                    assert!(
                        item.reorderable,
                        "main nav item `{}` must be reorderable",
                        item.key
                    );
                    item.key
                })
                .collect();
            assert_eq!(
                nav_keys,
                ["home", "my-nav-1", "my-nav-2", "history", "themes"]
            );

            assert_eq!(
                app.resolve_omnibar("my-nav-1/overview"),
                ShellOmnibarResolution::Navigate(TemplateRoute::MyNav1(MyNav1Section::Overview))
            );
            app.tabs_mut()
                .navigate_current(TemplateRoute::MyNav1(MyNav1Section::Overview));
            app.on_tabs_changed();
            let nav1_overview = render_frame(&ctx, &mut app);
            assert!(
                nav1_overview.contains("My Nav 1 Overview"),
                "{nav1_overview}"
            );
            assert!(
                nav1_overview.contains("Placeholder Resource"),
                "{nav1_overview}"
            );
            assert!(nav1_overview.contains("Settings"), "{nav1_overview}");

            app.tabs_mut()
                .navigate_current(TemplateRoute::MyNav1(MyNav1Section::Settings));
            app.on_tabs_changed();
            let nav1_settings = render_frame(&ctx, &mut app);
            assert!(
                nav1_settings.contains("Placeholder settings"),
                "{nav1_settings}"
            );
            assert!(nav1_settings.contains("ShellCheckbox"), "{nav1_settings}");

            app.tabs_mut()
                .navigate_current(TemplateRoute::MyNav2(MyNav2Section::Overview));
            app.on_tabs_changed();
            let alpha_id = template_shell_views::overview_row_id(&app.overview_rows[0]);
            app.overview_checked.insert(alpha_id, true);
            let nav2_overview = render_frame(&ctx, &mut app);
            assert!(nav2_overview.contains("Alpha Widget"), "{nav2_overview}");
            assert!(nav2_overview.contains("1 selected"), "{nav2_overview}");
            assert!(nav2_overview.contains("Group by · None"), "{nav2_overview}");
            assert!(nav2_overview.contains("+ Add filter"), "{nav2_overview}");
            assert!(
                nav2_overview.contains("Showing 5 of 5 entries"),
                "{nav2_overview}"
            );
            app.pending_actions
                .push(TemplateViewAction::MarkSelectedOverviewStatus("Review"));
            let _ = render_frame(&ctx, &mut app);
            assert_eq!(app.overview_rows[0].status, "Review");
            assert_eq!(app.overview_checked.len(), 0);

            eyre::Ok(())
        })
    }

    #[test]
    fn headless_portal_shell_renders_explorer_tree_history_themes_and_splits() -> eyre::Result<()> {
        let temp = tempfile::tempdir()?;
        let token = CancellationToken::new();
        token.with_scope(|scope| {
            let mut app = TemplateShellApp::new(temp.path(), None, scope.clone());
            let ctx = Context::default();

            app.tabs_mut()
                .navigate_current(TemplateRoute::MyNav2(MyNav2Section::Overview));
            app.on_tabs_changed();

            assert_eq!(
                app.resolve_omnibar("my-nav-2/explorer/alpha-widget"),
                ShellOmnibarResolution::Navigate(TemplateRoute::MyNav2(MyNav2Section::Explorer {
                    selected_item: Some("alpha-widget".to_owned()),
                }))
            );
            app.tabs_mut()
                .navigate_current(TemplateRoute::MyNav2(MyNav2Section::Explorer {
                    selected_item: Some("alpha-widget".to_owned()),
                }));
            app.on_tabs_changed();
            let nav2_explorer = render_frame(&ctx, &mut app);
            assert!(nav2_explorer.contains("All items"), "{nav2_explorer}");
            assert!(
                nav2_explorer.contains("Selected item · Alpha Widget"),
                "{nav2_explorer}"
            );
            assert!(nav2_explorer.contains("Workspace Root"), "{nav2_explorer}");
            assert!(nav2_explorer.contains("Core Components"), "{nav2_explorer}");
            assert!(nav2_explorer.contains("Hide Data nav"), "{nav2_explorer}");
            assert!(nav2_explorer.contains('+'), "{nav2_explorer}");
            assert!(nav2_explorer.contains('−'), "{nav2_explorer}");
            assert!(
                nav2_explorer.contains("Showing 9 of 9 entries"),
                "{nav2_explorer}"
            );

            assert!(app.tabs_mut().back());
            assert_eq!(
                app.tabs().active(),
                &TemplateRoute::MyNav2(MyNav2Section::Overview)
            );
            assert!(app.tabs_mut().forward());
            assert_eq!(
                app.tabs().active(),
                &TemplateRoute::MyNav2(MyNav2Section::Explorer {
                    selected_item: Some("alpha-widget".to_owned()),
                })
            );
            app.tabs_mut().navigate_current(TemplateRoute::History);
            app.on_tabs_changed();
            let history = render_frame(&ctx, &mut app);
            assert!(history.contains("Active tab visit trail"), "{history}");
            assert!(history.contains("my-nav-2/overview"), "{history}");
            assert!(
                history.contains("my-nav-2/explorer/alpha-widget"),
                "{history}"
            );

            app.tabs_mut().navigate_current(TemplateRoute::Themes);
            app.on_tabs_changed();
            let themes = render_frame(&ctx, &mut app);
            assert!(themes.contains("Active theme cascade"), "{themes}");
            assert!(themes.contains("Azure Portal Light"), "{themes}");
            assert!(themes.contains("Teamy Slate"), "{themes}");

            app.tabs_mut().navigate_current(TemplateRoute::Theme {
                theme_id: ShellThemeId::teamy_slate(),
                section: ShellThemeSection::Palette,
            });
            app.on_tabs_changed();
            let theme_detail = render_frame(&ctx, &mut app);
            assert!(theme_detail.contains("Teamy Slate"), "{theme_detail}");
            assert!(theme_detail.contains("Fork to edit"), "{theme_detail}");

            let pane = app.tabs().active_pane();
            app.tabs_mut().open_in_split(
                TemplateRoute::MyNav1(MyNav1Section::Overview),
                pane,
                PortalSplitSide::Right,
            );
            app.on_tabs_changed();
            let split = render_frame(&ctx, &mut app);
            assert!(split.contains("My Nav 1 Overview"), "{split}");
            assert!(split.contains("Teamy Slate"), "{split}");

            eyre::Ok(())
        })
    }
}
