//! Interactive placeholder settings state shown on `My Nav 1 / Settings`.

/// Placeholder preferences edited inside `My Nav 1 / Settings`.
///
/// TODO(template): replace with your application's persisted settings model.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateSettingsState {
    pub workspace_label: String,
    pub auto_refresh_enabled: bool,
    pub show_explorer_data_nav: bool,
    pub compact_table_rows: bool,
}

impl Default for TemplateSettingsState {
    fn default() -> Self {
        Self {
            workspace_label: "Placeholder Workspace".to_owned(),
            auto_refresh_enabled: true,
            show_explorer_data_nav: true,
            compact_table_rows: false,
        }
    }
}
