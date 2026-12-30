//! Deferred UI actions returned by template views to `TemplateShellApp`.

use super::template_route::TemplateRoute;
use cloud_terrastodon_ui_shell::shell_tab_open::ShellTabOpen;

/// Action emitted while rendering a template view and applied after `PortalShell::draw`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TemplateViewAction {
    Open(ShellTabOpen<TemplateRoute>),
    MarkSelectedOverviewStatus(&'static str),
    ClearOverviewSelection,
    ClearVisitHistory,
    RefreshSampleData,
}
