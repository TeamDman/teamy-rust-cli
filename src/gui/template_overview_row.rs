//! Placeholder reflected table row displayed on `My Nav 2 / Overview`.

use facet::Facet;
use jiff::Timestamp;

/// Sample record rendered in the `My Nav 2 / Overview` [`cloud_terrastodon_ui_shell::reflected_table::ReflectedTable`].
///
/// TODO(template): replace with your domain inventory row type.
#[derive(Clone, Debug, Eq, Facet, PartialEq)]
pub struct TemplateOverviewRow {
    pub id: String,
    pub name: String,
    pub category: String,
    pub status: String,
    pub owner: String,
    pub item_count: u32,
    pub updated_at: Timestamp,
    pub explorer_item: String,
    pub summary: String,
}

impl TemplateOverviewRow {
    /// Deterministic placeholder inventory rows for the template overview table.
    #[must_use]
    pub fn sample_rows() -> Vec<Self> {
        let base = Timestamp::from_second(1_760_000_000).unwrap_or(Timestamp::UNIX_EPOCH);
        let minutes_ago = |mins: i64| {
            base.checked_sub(jiff::Span::new().seconds(mins.saturating_mul(60)))
                .unwrap_or(base)
        };
        vec![
            Self {
                id: "item-alpha".to_owned(),
                name: "Alpha Widget".to_owned(),
                category: "Core".to_owned(),
                status: "Ready".to_owned(),
                owner: "Team A".to_owned(),
                item_count: 14,
                updated_at: minutes_ago(5),
                explorer_item: "alpha-widget".to_owned(),
                summary: "Primary placeholder resource wired to My Nav 2 Explorer.".to_owned(),
            },
            Self {
                id: "item-beta".to_owned(),
                name: "Beta Service".to_owned(),
                category: "Core".to_owned(),
                status: "Ready".to_owned(),
                owner: "Team A".to_owned(),
                item_count: 8,
                updated_at: minutes_ago(42),
                explorer_item: "beta-service".to_owned(),
                summary: "Secondary placeholder service showing multi-select and grouping."
                    .to_owned(),
            },
            Self {
                id: "item-gamma".to_owned(),
                name: "Gamma Pipeline".to_owned(),
                category: "Automation".to_owned(),
                status: "Review".to_owned(),
                owner: "Team B".to_owned(),
                item_count: 23,
                updated_at: minutes_ago(180),
                explorer_item: "gamma-pipeline".to_owned(),
                summary: "Sample workflow item demonstrating column filtering and sorting."
                    .to_owned(),
            },
            Self {
                id: "item-delta".to_owned(),
                name: "Delta Archive".to_owned(),
                category: "Storage".to_owned(),
                status: "Paused".to_owned(),
                owner: "Team B".to_owned(),
                item_count: 5,
                updated_at: minutes_ago(720),
                explorer_item: "delta-archive".to_owned(),
                summary: "Sample cold storage placeholder with inline Facet JSON inspection."
                    .to_owned(),
            },
            Self {
                id: "item-epsilon".to_owned(),
                name: "Epsilon Metric".to_owned(),
                category: "Telemetry".to_owned(),
                status: "Ready".to_owned(),
                owner: "Team C".to_owned(),
                item_count: 31,
                updated_at: minutes_ago(1_440),
                explorer_item: "epsilon-metric".to_owned(),
                summary: "Sample diagnostic source linked directly to the Explorer tree."
                    .to_owned(),
            },
        ]
    }
}
