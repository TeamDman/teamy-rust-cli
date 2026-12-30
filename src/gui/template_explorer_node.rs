//! Placeholder hierarchical tree node displayed in `My Nav 2 / Explorer`.

use facet::Facet;

/// One row in the `My Nav 2 / Explorer` hierarchical tree table and optional Data nav.
///
/// TODO(template): replace with your domain tree/explorer node type.
#[derive(Clone, Debug, Eq, Facet, PartialEq)]
pub struct TemplateExplorerNode {
    pub key: String,
    pub parent_key: Option<String>,
    pub name: String,
    pub kind: String,
    pub is_folder: bool,
    pub status: String,
    pub size_label: String,
    pub description: String,
}

impl TemplateExplorerNode {
    fn folder(
        key: &str,
        parent_key: Option<&str>,
        name: &str,
        status: &str,
        size_label: &str,
        description: &str,
    ) -> Self {
        Self {
            key: key.to_owned(),
            parent_key: parent_key.map(str::to_owned),
            name: name.to_owned(),
            kind: "Folder".to_owned(),
            is_folder: true,
            status: status.to_owned(),
            size_label: size_label.to_owned(),
            description: description.to_owned(),
        }
    }

    fn item(
        key: &str,
        parent_key: &str,
        name: &str,
        status: &str,
        size_label: &str,
        description: &str,
    ) -> Self {
        Self {
            key: key.to_owned(),
            parent_key: Some(parent_key.to_owned()),
            name: name.to_owned(),
            kind: "Item".to_owned(),
            is_folder: false,
            status: status.to_owned(),
            size_label: size_label.to_owned(),
            description: description.to_owned(),
        }
    }

    /// Deterministic 3-level placeholder hierarchy demonstrating `+`/`−` layer expand/collapse,
    /// guide lines, folders-first sibling sorting, search ancestor context, and Data nav selection.
    #[must_use]
    pub fn sample_nodes() -> Vec<Self> {
        vec![
            Self::folder(
                "workspace-root",
                None,
                "Workspace Root",
                "Active",
                "5 items",
                "Top-level placeholder folder grouping core and automation modules.",
            ),
            Self::folder(
                "core-group",
                Some("workspace-root"),
                "Core Components",
                "Active",
                "2 items",
                "Nested placeholder group illustrating level-by-level tree expansion.",
            ),
            Self::item(
                "alpha-widget",
                "core-group",
                "Alpha Widget",
                "Ready",
                "14 KB",
                "Leaf item under Core Components (`my-nav-2/explorer/alpha-widget`).",
            ),
            Self::item(
                "beta-service",
                "core-group",
                "Beta Service",
                "Ready",
                "8 KB",
                "Leaf item under Core Components (`my-nav-2/explorer/beta-service`).",
            ),
            Self::folder(
                "operations-group",
                Some("workspace-root"),
                "Operations",
                "Active",
                "2 items",
                "Second nested group showing continuation tree guide lines.",
            ),
            Self::item(
                "gamma-pipeline",
                "operations-group",
                "Gamma Pipeline",
                "Review",
                "23 KB",
                "Leaf item under Operations (`my-nav-2/explorer/gamma-pipeline`).",
            ),
            Self::item(
                "epsilon-metric",
                "operations-group",
                "Epsilon Metric",
                "Ready",
                "31 KB",
                "Leaf item under Operations (`my-nav-2/explorer/epsilon-metric`).",
            ),
            Self::folder(
                "archive-root",
                None,
                "Archive Root",
                "Paused",
                "1 item",
                "Second top-level root folder showing multi-root forest support.",
            ),
            Self::item(
                "delta-archive",
                "archive-root",
                "Delta Archive",
                "Paused",
                "5 KB",
                "Leaf item under Archive Root (`my-nav-2/explorer/delta-archive`).",
            ),
        ]
    }
}
