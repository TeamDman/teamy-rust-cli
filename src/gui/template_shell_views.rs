//! Placeholder views rendered inside `TemplateShellApp`'s View region.

use super::my_nav1_section::MyNav1Section;
use super::my_nav2_section::MyNav2Section;
use super::template_explorer_node::TemplateExplorerNode;
use super::template_icon::TemplateIcon;
use super::template_overview_row::TemplateOverviewRow;
use super::template_route::TemplateRoute;
use super::template_settings_state::TemplateSettingsState;
use super::template_view_action::TemplateViewAction;
use super::template_visit_entry::TemplateVisitEntry;
use cloud_terrastodon_ui_shell::portal_tabs::PortalTabs;
use cloud_terrastodon_ui_shell::reflected_table::ReflectedTable;
use cloud_terrastodon_ui_shell::reflected_table_column::ReflectedTableColumn;
use cloud_terrastodon_ui_shell::reflected_table_hierarchy::ReflectedTableHierarchy;
use cloud_terrastodon_ui_shell::reflected_value::ReflectedValue;
use cloud_terrastodon_ui_shell::reflected_value_presentation::ReflectedValuePresentation;
use cloud_terrastodon_ui_shell::shell_checkbox::ShellCheckbox;
use cloud_terrastodon_ui_shell::shell_icon::ShellIcon;
use cloud_terrastodon_ui_shell::shell_navigation_tile::navigation_tile;
use cloud_terrastodon_ui_shell::shell_tab_open::ShellTabOpen;
use cloud_terrastodon_ui_shell::shell_theme_resource::ShellThemeResource;
use cloud_terrastodon_ui_shell::sidebar_expansion_toggle::sidebar_vertical_expand_button;
use cloud_terrastodon_ui_shell::sidebar_state::SidebarState;
use cloud_terrastodon_ui_shell::ui_theme_colors::UiThemeColors;
use eframe::egui::Align;
use eframe::egui::CentralPanel;
use eframe::egui::Color32;
use eframe::egui::CursorIcon;
use eframe::egui::Frame;
use eframe::egui::Grid;
use eframe::egui::Id;
use eframe::egui::Layout;
use eframe::egui::Margin;
use eframe::egui::RichText;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::TextEdit;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::Vec2;
use jiff::tz::TimeZone;
use std::collections::HashMap;

/// Render the `Home` landing view with quick-open cards and spatial shell overview.
pub fn show_home(
    ui: &mut Ui,
    overview_count: usize,
    explorer_count: usize,
    visit_count: usize,
) -> Option<TemplateViewAction> {
    let mut action = None;
    ScrollArea::vertical()
        .id_salt("template-home")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.heading("Welcome to Teamy Rust CLI");
            ui.weak(
                "Portal shell template powered by cloud_terrastodon_ui_shell — replace placeholder items with your domain views.",
            );
            ui.add_space(12.0);

            ui.strong("Quick open (click, Ctrl/middle-click, right-click to split, or drag to tear off)");
            ui.add_space(6.0);

            let cards = [
                (
                    "My Nav 1 · Overview",
                    "Resource header + zero-margin Resource nav with Overview and Settings.",
                    TemplateIcon::MyNav1,
                    TemplateRoute::MyNav1(MyNav1Section::Overview),
                ),
                (
                    "My Nav 2 · Overview",
                    "Facet-reflected table with ShellCheckbox multi-select, filters, grouping, and JSON row details.",
                    TemplateIcon::MyNav2,
                    TemplateRoute::MyNav2(MyNav2Section::Overview),
                ),
                (
                    "My Nav 2 · Explorer",
                    "Hierarchical tree table (+/- expand one level) paired with optional collapsible Data nav.",
                    TemplateIcon::Explorer,
                    TemplateRoute::MyNav2(MyNav2Section::Explorer {
                        selected_item: None,
                    }),
                ),
                (
                    "Themes",
                    "Built-in Light, Dark, and Auto (System) presets plus shared forkable custom themes.",
                    TemplateIcon::Themes,
                    TemplateRoute::Themes,
                ),
                (
                    "History",
                    "Per-tab visit breadcrumbs, Back/Forward (Alt+Left/Right or mouse Extra1/Extra2), and session trail.",
                    TemplateIcon::History,
                    TemplateRoute::History,
                ),
            ];

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                for (title, description, icon, route) in cards {
                    if let Some(open) = quick_open_card(ui, title, description, icon, route) {
                        action = Some(TemplateViewAction::Open(open));
                    }
                }
            });

            ui.add_space(14.0);
            section_card(ui, |ui| {
                ui.strong("Shell hierarchy included out of the box");
                ui.add_space(4.0);
                ui.label(
                    "Omnibar (Ctrl+L) -> Tabs (reorder, pin, group, split, tear-off) -> Main nav (horizontal & vertical collapse, drag-to-split/tear-off) -> History & Hierarchy breadcrumbs -> Resource header -> Resource nav -> optional Data nav -> View -> Status bar.",
                );
                ui.add_space(4.0);
                ui.weak(format!(
                    "Placeholder dataset: {overview_count} overview rows · {explorer_count} explorer tree nodes · {visit_count} recorded visits"
                ));
            });
        });
    action
}

/// Render `My Nav 1 / Overview`.
pub fn show_my_nav1_overview(
    ui: &mut Ui,
    settings: &TemplateSettingsState,
) -> Option<TemplateViewAction> {
    let mut action = None;
    ScrollArea::vertical()
        .id_salt("template-my-nav-1-overview")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            section_card(ui, |ui| {
                ui.strong("My Nav 1 Overview");
                ui.add_space(4.0);
                ui.label(
                    "This placeholder resource shows the standard Resource header stacked above a zero-margin Resource nav rail (Overview, Settings) beside View.",
                );
                ui.add_space(8.0);
                Grid::new("template-my-nav-1-summary")
                    .num_columns(2)
                    .spacing([18.0, 6.0])
                    .show(ui, |ui| {
                        ui.weak("Workspace label");
                        ui.strong(&settings.workspace_label);
                        ui.end_row();

                        ui.weak("Auto refresh");
                        ui.label(if settings.auto_refresh_enabled {
                            "Enabled"
                        } else {
                            "Disabled"
                        });
                        ui.end_row();

                        ui.weak("Explorer Data nav");
                        ui.label(if settings.show_explorer_data_nav {
                            "Shown"
                        } else {
                            "Hidden"
                        });
                        ui.end_row();

                        ui.weak("Table row density");
                        ui.label(if settings.compact_table_rows {
                            "Compact (24 px)"
                        } else {
                            "Comfortable (28 px)"
                        });
                        ui.end_row();
                    });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let settings_link = ui.link("Edit settings");
                    if let Some(open) = ShellTabOpen::from_navigation_item(
                        &settings_link,
                        || TemplateRoute::MyNav1(MyNav1Section::Settings),
                        |drag| {
                            "Settings".clone_into(&mut drag.title);
                            drag.icon = TemplateIcon::Settings.into_shell_icon();
                        },
                    ) {
                        action = Some(TemplateViewAction::Open(open));
                    }
                    ui.separator();
                    let explorer_link = ui.link("Open My Nav 2 Explorer");
                    if let Some(open) = ShellTabOpen::from_navigation_item(
                        &explorer_link,
                        || {
                            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                                selected_item: None,
                            })
                        },
                        |drag| {
                            "Explorer".clone_into(&mut drag.title);
                            drag.icon = TemplateIcon::Explorer.into_shell_icon();
                        },
                    ) {
                        action = Some(TemplateViewAction::Open(open));
                    }
                });
            });
        });
    action
}

/// Render `My Nav 1 / Settings` using `ShellCheckbox` controls.
pub fn show_my_nav1_settings(ui: &mut Ui, settings: &mut TemplateSettingsState) {
    ScrollArea::vertical()
        .id_salt("template-my-nav-1-settings")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            section_card(ui, |ui| {
                ui.strong("Placeholder settings");
                ui.weak("Checkboxes use ShellCheckbox so they stay crisp and square across rounded themes.");
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("Workspace label:");
                    ui.add(
                        TextEdit::singleline(&mut settings.workspace_label)
                            .desired_width(260.0),
                    );
                });
                ui.add_space(6.0);
                ui.add(ShellCheckbox::new(
                    &mut settings.auto_refresh_enabled,
                    "Enable placeholder auto-refresh indicator",
                ));
                ui.add(ShellCheckbox::new(
                    &mut settings.show_explorer_data_nav,
                    "Show optional Data nav inside My Nav 2 / Explorer",
                ));
                ui.add(ShellCheckbox::new(
                    &mut settings.compact_table_rows,
                    "Use compact table row height (24 px vs 28 px)",
                ));
            });
        });
}

/// Render `My Nav 2 / Overview`: a `ReflectedTable` with `ShellCheckbox` multi-select,
/// bulk selection actions, grouping, filters, sorting, and inline Facet row inspection.
pub fn show_my_nav2_overview(
    ui: &mut Ui,
    rows: &[TemplateOverviewRow],
    checked_rows: &mut HashMap<Id, bool>,
    compact_rows: bool,
) -> Option<TemplateViewAction> {
    let mut action = None;
    let selected_count = rows
        .iter()
        .filter(|row| checked_rows.get(&overview_row_id(row)) == Some(&true))
        .count();

    if selected_count > 0 {
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{selected_count} selected"));
            if ui.button("Mark Ready").clicked() {
                action = Some(TemplateViewAction::MarkSelectedOverviewStatus("Ready"));
            }
            if ui.button("Mark Review").clicked() {
                action = Some(TemplateViewAction::MarkSelectedOverviewStatus("Review"));
            }
            if ui.small_button("Clear selection").clicked() {
                action = Some(TemplateViewAction::ClearOverviewSelection);
            }
        });
        ui.add_space(4.0);
    }

    let columns = [
        ReflectedTableColumn::new("Name", "name")
            .with_width(180.0)
            .with_identifier("id")
            .with_shell_icon(|_, _| Some(TemplateIcon::Item.into_shell_icon()))
            .with_navigation(open_overview_row_in_explorer),
        ReflectedTableColumn::new("Category", "category")
            .with_width(110.0)
            .groupable(),
        ReflectedTableColumn::new("Status", "status")
            .with_width(96.0)
            .groupable(),
        ReflectedTableColumn::new("Owner", "owner")
            .with_width(96.0)
            .groupable(),
        ReflectedTableColumn::new("Items", "item_count").with_width(72.0),
        ReflectedTableColumn::new("Updated", "updated_at")
            .with_key("updated_delta")
            .with_width(110.0)
            .with_presentation(ReflectedValuePresentation::RelativeTime),
        ReflectedTableColumn::new("Updated at", "updated_at")
            .with_key("updated_at")
            .with_width(156.0)
            .with_presentation(ReflectedValuePresentation::LocalDateTime)
            .hidden_by_default(),
        ReflectedTableColumn::new("Summary", "summary").with_width(280.0),
    ];

    let row_height = if compact_rows { 24.0 } else { 28.0 };
    if let Some(open) = ReflectedTable::new("template-my-nav-2-overview", &columns)
        .with_result_count()
        .with_row_height(row_height)
        .with_object_inspector()
        .with_row_expansion_controls()
        .with_search_hint("Search placeholder rows by name, category, status, owner, or summary")
        .initially_sorted_by("name")
        .show_explorable(ui, rows, overview_row_id, checked_rows)
    {
        action = Some(TemplateViewAction::Open(open));
    }
    action
}

/// Render `My Nav 2 / Explorer`: optional collapsible Data nav alongside a hierarchical
/// `ReflectedTable::show_explorable_tree` (`+`/`−` expand/collapse one level) and item detail card.
pub fn show_my_nav2_explorer(
    ui: &mut Ui,
    nodes: &[TemplateExplorerNode],
    selected_item: Option<&str>,
    checked_rows: &mut HashMap<Id, bool>,
    data_nav_enabled: bool,
    data_nav_state: &mut SidebarState,
    compact_rows: bool,
) -> Option<TemplateViewAction> {
    let mut action = None;
    let bounds = ui.available_rect_before_wrap();
    if !bounds.is_positive() {
        return None;
    }

    let mut container = ui.new_child(
        UiBuilder::new()
            .id_salt("template-explorer-workspace")
            .max_rect(bounds)
            .layout(Layout::top_down(Align::Min)),
    );
    container.shrink_clip_rect(bounds);

    let palette = ShellThemeResource::active(&container).palette;
    if data_nav_enabled
        && !data_nav_state.collapsed_vertically
        && let Some(open) = show_explorer_data_nav(
            &mut container,
            nodes,
            selected_item,
            data_nav_state,
            palette.sidebar_color(),
        )
    {
        action = Some(TemplateViewAction::Open(open));
    }

    let canvas = palette.canvas_color();
    CentralPanel::default()
        .frame(
            Frame::new()
                .fill(canvas)
                .inner_margin(Margin::symmetric(16, 12)),
        )
        .show(&mut container, |ui| {
            if data_nav_enabled && data_nav_state.collapsed_vertically {
                ui.horizontal(|ui| {
                    sidebar_vertical_expand_button(
                        ui,
                        &mut data_nav_state.collapsed_vertically,
                        "data navigation",
                        false,
                    );
                    ui.weak("Data nav collapsed");
                });
                ui.add_space(4.0);
            }

            if let Some(item_key) = selected_item {
                if let Some(next) = show_explorer_item_detail(ui, nodes, item_key) {
                    action = Some(next);
                }
                ui.add_space(10.0);
            }

            if let Some(open) = show_explorer_tree_table(ui, nodes, checked_rows, compact_rows) {
                action = Some(TemplateViewAction::Open(open));
            }
        });

    action
}

fn show_explorer_data_nav(
    ui: &mut Ui,
    nodes: &[TemplateExplorerNode],
    selected_item: Option<&str>,
    data_nav_state: &mut SidebarState,
    sidebar_fill: Color32,
) -> Option<ShellTabOpen<TemplateRoute>> {
    data_nav_state.show(
        ui,
        Id::new("template-explorer-data-nav"),
        "data navigation",
        190.0,
        Frame::new().fill(sidebar_fill),
        |ui, show_labels| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ScrollArea::vertical()
                .id_salt("template-explorer-data-nav-scroll")
                .show(ui, |ui| {
                    let mut open = None;
                    if let Some(next) = navigation_tile(
                        ui,
                        "All items",
                        TemplateIcon::Explorer.into_shell_icon(),
                        selected_item.is_none(),
                        show_labels,
                        || {
                            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                                selected_item: None,
                            })
                        },
                    ) {
                        open = Some(next);
                    }
                    for node in nodes.iter().filter(|node| !node.is_folder) {
                        let key = node.key.clone();
                        let active = selected_item == Some(node.key.as_str());
                        if let Some(next) = navigation_tile(
                            ui,
                            &node.name,
                            TemplateIcon::Item.into_shell_icon(),
                            active,
                            show_labels,
                            || {
                                TemplateRoute::MyNav2(MyNav2Section::Explorer {
                                    selected_item: Some(key),
                                })
                            },
                        ) {
                            open = Some(next);
                        }
                    }
                    open
                })
                .inner
        },
    )
}

fn show_explorer_tree_table(
    ui: &mut Ui,
    nodes: &[TemplateExplorerNode],
    checked_rows: &mut HashMap<Id, bool>,
    compact_rows: bool,
) -> Option<ShellTabOpen<TemplateRoute>> {
    let columns = [
        ReflectedTableColumn::new("Name", "name")
            .with_width(230.0)
            .with_identifier("key")
            .with_shell_icon(explorer_node_icon)
            .with_navigation(open_explorer_node),
        ReflectedTableColumn::new("Kind", "kind").with_width(90.0),
        ReflectedTableColumn::new("Status", "status").with_width(92.0),
        ReflectedTableColumn::new("Size", "size_label").with_width(88.0),
        ReflectedTableColumn::new("Description", "description").with_width(300.0),
    ];
    let key_of = |node: &TemplateExplorerNode| node.key.clone();
    let parent_key_of = |node: &TemplateExplorerNode| node.parent_key.clone();
    let is_group = |node: &TemplateExplorerNode| node.is_folder;
    let hierarchy = ReflectedTableHierarchy::new("name", &key_of, &parent_key_of)
        .with_group_predicate(&is_group)
        .folders_first()
        .initially_expanded_layers(1);

    let row_height = if compact_rows { 24.0 } else { 28.0 };
    ReflectedTable::new("template-my-nav-2-explorer-tree", &columns)
        .with_result_count()
        .with_row_height(row_height)
        .with_object_inspector()
        .with_search_hint("Filter explorer tree (matching leaves keep ancestor context)")
        .initially_sorted_by("name")
        .show_explorable_tree(
            ui,
            nodes,
            &hierarchy,
            |node| Id::new(("template-explorer-node", &node.key)),
            checked_rows,
        )
}

fn show_explorer_item_detail(
    ui: &mut Ui,
    nodes: &[TemplateExplorerNode],
    item_key: &str,
) -> Option<TemplateViewAction> {
    let mut action = None;
    section_card(ui, |ui| {
        if let Some(node) = nodes.iter().find(|entry| entry.key == item_key) {
            ui.horizontal(|ui| {
                ui.strong(format!("Selected item · {}", node.name));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clear_link = ui.link("Show all items");
                    if let Some(open) = ShellTabOpen::from_navigation_response(&clear_link, || {
                        TemplateRoute::MyNav2(MyNav2Section::Explorer {
                            selected_item: None,
                        })
                    }) {
                        action = Some(TemplateViewAction::Open(open));
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.monospace(format!("my-nav-2/explorer/{}", node.key));
                ui.separator();
                ui.label(format!("Kind: {}", node.kind));
                ui.separator();
                ui.label(format!("Status: {}", node.status));
                ui.separator();
                ui.label(format!("Size: {}", node.size_label));
            });
            ui.add_space(4.0);
            ui.label(&node.description);
        } else {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                format!("No placeholder explorer item matched `{item_key}`."),
            );
            let back = ui.link("Return to Explorer");
            if let Some(open) = ShellTabOpen::from_navigation_response(&back, || {
                TemplateRoute::MyNav2(MyNav2Section::Explorer {
                    selected_item: None,
                })
            }) {
                action = Some(TemplateViewAction::Open(open));
            }
        }
    });
    action
}

/// Render the `History` view showing active tab visits and full session history.
pub fn show_history(
    ui: &mut Ui,
    tabs: &PortalTabs<TemplateRoute>,
    visits: &[TemplateVisitEntry],
) -> Option<TemplateViewAction> {
    let mut action = None;
    ScrollArea::vertical()
        .id_salt("template-history")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("History");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !visits.is_empty() && ui.button("Clear session history").clicked() {
                        action = Some(TemplateViewAction::ClearVisitHistory);
                    }
                });
            });
            ui.weak(
                "Navigate Back/Forward with the Omnibar arrows, Alt+Left / Alt+Right, or mouse Extra1 / Extra2 side buttons.",
            );
            ui.add_space(10.0);

            section_card(ui, |ui| {
                ui.strong("Active tab visit trail");
                ui.add_space(4.0);
                if let Some(tab) = tabs.tab(tabs.active_id()) {
                    let (trail, position) = tab.history();
                    for (idx, route) in trail.iter().enumerate() {
                        let address = route.canonical_address();
                        let label = if idx == position {
                            format!("● {address} (current)")
                        } else {
                            format!("  {address}")
                        };
                        let link = ui.link(label);
                        if let Some(open) =
                            ShellTabOpen::from_navigation_response(&link, || route.clone())
                        {
                            action = Some(TemplateViewAction::Open(open));
                        }
                    }
                }
            });

            ui.add_space(10.0);
            section_card(ui, |ui| {
                ui.strong(format!("Session history ({})", visits.len()));
                ui.add_space(4.0);
                if visits.is_empty() {
                    ui.weak("No routes visited yet.");
                } else {
                    let zone = TimeZone::system();
                    for entry in visits.iter().rev() {
                        let local = entry.visited_at.to_zoned_datetime(zone.clone());
                        let time_text = local.strftime("%H:%M:%S").to_string();
                        ui.horizontal_wrapped(|ui| {
                            ui.weak(time_text);
                            let link = ui.link(&entry.title);
                            if let Some(open) = ShellTabOpen::from_navigation_response(&link, || {
                                entry.route.clone()
                            }) {
                                action = Some(TemplateViewAction::Open(open));
                            }
                            ui.weak(entry.route.canonical_address());
                        });
                    }
                }
            });
        });
    action
}

pub fn overview_row_id(row: &TemplateOverviewRow) -> Id {
    Id::new(("template-overview-row", &row.id))
}

fn open_overview_row_in_explorer(row: ReflectedValue<'_>) -> Option<ShellTabOpen<TemplateRoute>> {
    let entry = row.get::<TemplateOverviewRow>()?;
    Some(ShellTabOpen::Current(TemplateRoute::MyNav2(
        MyNav2Section::Explorer {
            selected_item: Some(entry.explorer_item.clone()),
        },
    )))
}

fn explorer_node_icon(_ui: &Ui, row: ReflectedValue<'_>) -> Option<ShellIcon> {
    let entry = row.get::<TemplateExplorerNode>()?;
    let icon = if entry.is_folder {
        TemplateIcon::Folder
    } else {
        TemplateIcon::Item
    };
    Some(icon.into_shell_icon())
}

fn open_explorer_node(row: ReflectedValue<'_>) -> Option<ShellTabOpen<TemplateRoute>> {
    let entry = row.get::<TemplateExplorerNode>()?;
    if entry.is_folder {
        return None;
    }
    Some(ShellTabOpen::Current(TemplateRoute::MyNav2(
        MyNav2Section::Explorer {
            selected_item: Some(entry.key.clone()),
        },
    )))
}

fn quick_open_card(
    ui: &mut Ui,
    title: &str,
    description: &str,
    icon: TemplateIcon,
    route: TemplateRoute,
) -> Option<ShellTabOpen<TemplateRoute>> {
    let palette = ShellThemeResource::active(ui).palette;
    let card_size = Vec2::new(260.0, 92.0);
    let (rect, response) = ui.allocate_exact_size(card_size, Sense::click_and_drag());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let fill = if response.hovered() {
        palette.hover_color()
    } else {
        UiThemeColors::subtle_card_fill(ui.visuals())
    };
    let stroke = if response.hovered() || response.has_focus() {
        Stroke::new(1.0, palette.accent_color())
    } else {
        Stroke::new(1.0, UiThemeColors::subtle_border_color(ui.visuals()))
    };
    ui.painter().rect_filled(rect, 8.0, fill);
    ui.painter()
        .rect_stroke(rect, 8.0, stroke, StrokeKind::Inside);

    let inner = rect.shrink2(Vec2::new(12.0, 10.0));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(("template-home-card", title))
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    child.shrink_clip_rect(inner);
    child.horizontal(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
        icon.into_shell_icon()
            .paint_at(ui, icon_rect, palette.accent_color());
        ui.strong(title);
    });
    child.add_space(4.0);
    child.label(RichText::new(description).small().weak());

    ShellTabOpen::from_navigation_item(
        &response,
        move || route,
        |drag| {
            title.clone_into(&mut drag.title);
            drag.icon = icon.into_shell_icon();
            drag.origin = rect;
        },
    )
}

fn section_card(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(UiThemeColors::subtle_card_fill(ui.visuals()))
        .stroke(Stroke::new(
            1.0,
            UiThemeColors::subtle_border_color(ui.visuals()),
        ))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });
}
