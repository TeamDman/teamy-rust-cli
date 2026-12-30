//! Resource navigation sections for the placeholder `My Nav 2` destination.

/// Sections shown in the Resource nav rail beneath the `My Nav 2` resource header.
///
/// TODO(template): rename or replace with your application's resource sections.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub enum MyNav2Section {
    /// Reflected table overview with `ShellCheckbox` multi-select (`my-nav-2/overview`).
    #[default]
    Overview,
    /// Hierarchical tree explorer with optional Data nav and item detail (`my-nav-2/explorer[/<item>]`).
    Explorer { selected_item: Option<String> },
}

impl MyNav2Section {
    #[must_use]
    pub const fn is_overview(&self) -> bool {
        matches!(self, Self::Overview)
    }

    #[must_use]
    pub const fn is_explorer(&self) -> bool {
        matches!(self, Self::Explorer { .. })
    }

    #[must_use]
    pub fn selected_item(&self) -> Option<&str> {
        match self {
            Self::Overview => None,
            Self::Explorer { selected_item } => selected_item.as_deref(),
        }
    }

    #[must_use]
    pub const fn section_label(&self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Explorer { .. } => "Explorer",
        }
    }
}
