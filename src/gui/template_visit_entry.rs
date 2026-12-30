//! Recorded navigation visit displayed on the `History` view.

use super::template_route::TemplateRoute;
use jiff::Timestamp;

/// One navigation visit captured by [`super::template_shell_app::TemplateShellApp`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateVisitEntry {
    pub route: TemplateRoute,
    pub title: String,
    pub visited_at: Timestamp,
}
