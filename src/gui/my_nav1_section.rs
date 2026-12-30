//! Resource navigation sections for the placeholder `My Nav 1` destination.

use arbitrary::Arbitrary;
use facet::Facet;

/// Sections shown in the Resource nav rail beneath the `My Nav 1` resource header.
///
/// TODO(template): rename or replace with your application's resource sections.
#[derive(Arbitrary, Clone, Copy, Debug, Default, Eq, Facet, Hash, PartialEq)]
#[repr(u8)]
pub enum MyNav1Section {
    /// Summary overview section (`my-nav-1/overview`).
    #[default]
    Overview,
    /// Interactive placeholder settings section (`my-nav-1/settings`).
    Settings,
}

impl MyNav1Section {
    /// Ordered sections rendered in the `My Nav 1` Resource nav rail.
    pub const ALL: [Self; 2] = [Self::Overview, Self::Settings];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Settings => "Settings",
        }
    }

    #[must_use]
    pub const fn cli_key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Settings => "settings",
        }
    }

    #[must_use]
    pub fn parse_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "overview" => Some(Self::Overview),
            "settings" => Some(Self::Settings),
            _ => None,
        }
    }
}
