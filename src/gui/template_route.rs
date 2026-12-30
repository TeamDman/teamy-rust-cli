//! Typed omnibar and tab routes for the desktop portal shell template.

use super::my_nav1_section::MyNav1Section;
use super::my_nav2_section::MyNav2Section;
use cloud_terrastodon_ui_shell::portal_route::PortalRoute;
use cloud_terrastodon_ui_shell::shell_omnibar_resolution::ShellOmnibarResolution;
use cloud_terrastodon_ui_shell::shell_theme_id::ShellThemeId;
use cloud_terrastodon_ui_shell::shell_theme_route::ShellThemeRoute;
use cloud_terrastodon_ui_shell::shell_theme_section::ShellThemeSection;
use std::fmt;
use std::str::FromStr;

/// Typed destination stored in the template's [`cloud_terrastodon_ui_shell::portal_tabs::PortalTabs`].
///
/// Every route formats to a canonical omnibar address that round-trips losslessly through
/// [`Self::parse`]:
/// - `home`
/// - `history`
/// - `themes` / `themes/<theme-id>[/<section>]`
/// - `my-nav-1/overview`, `my-nav-1/settings`
/// - `my-nav-2/overview`, `my-nav-2/explorer`, `my-nav-2/explorer/<item>`
///
/// TODO(template): replace placeholder routes with your application's real destinations.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub enum TemplateRoute {
    /// Landing page with quick-open cards and shell overview (`home`).
    #[default]
    Home,
    /// Placeholder Resource 1 (`my-nav-1/overview`, `my-nav-1/settings`).
    MyNav1(MyNav1Section),
    /// Placeholder Resource 2 (`my-nav-2/overview`, `my-nav-2/explorer`, `my-nav-2/explorer/<item>`).
    MyNav2(MyNav2Section),
    /// Visit history and navigation overview (`history`).
    History,
    /// Shared built-in and custom Theme inventory (`themes`).
    Themes,
    /// Single Theme resource inspector/editor (`themes/<theme-id>[/<section>]`).
    Theme {
        theme_id: ShellThemeId,
        section: ShellThemeSection,
    },
}

impl PortalRoute for TemplateRoute {
    fn home() -> Self {
        Self::Home
    }

    fn fallback_after_delete(&self) -> Self {
        match self {
            Self::Theme { .. } => Self::Themes,
            Self::MyNav2(MyNav2Section::Explorer {
                selected_item: Some(_),
            }) => Self::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }),
            Self::Home | Self::MyNav1(_) | Self::MyNav2(_) | Self::History | Self::Themes => {
                Self::Home
            }
        }
    }
}

impl ShellThemeRoute for TemplateRoute {
    fn themes_inventory_route() -> Self {
        Self::Themes
    }

    fn theme_detail_route(id: ShellThemeId, section: ShellThemeSection) -> Self {
        Self::Theme {
            theme_id: id,
            section,
        }
    }
}

impl TemplateRoute {
    /// Canonical omnibar and CLI route address with lossless round-trip parsing.
    #[must_use]
    pub fn canonical_address(&self) -> String {
        match self {
            Self::Home => "home".to_owned(),
            Self::History => "history".to_owned(),
            Self::Themes => "themes".to_owned(),
            Self::Theme { theme_id, section } => {
                if *section == ShellThemeSection::Overview {
                    format!("themes/{theme_id}")
                } else {
                    format!("themes/{theme_id}/{}", section.cli_key())
                }
            }
            Self::MyNav1(section) => format!("my-nav-1/{}", section.cli_key()),
            Self::MyNav2(MyNav2Section::Overview) => "my-nav-2/overview".to_owned(),
            Self::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }) => "my-nav-2/explorer".to_owned(),
            Self::MyNav2(MyNav2Section::Explorer {
                selected_item: Some(item),
            }) => format!("my-nav-2/explorer/{item}"),
        }
    }

    /// Validate an explorer item slug (`my-nav-2/explorer/<item>`).
    #[must_use]
    pub fn is_valid_item_slug(slug: &str) -> bool {
        !slug.is_empty()
            && !slug.chars().any(char::is_whitespace)
            && !slug.contains('/')
            && !slug.contains('\\')
            && !slug.chars().any(char::is_control)
    }

    /// Structural parent trail from `Home` down to this route (inclusive).
    #[must_use]
    pub fn hierarchy(&self) -> Vec<Self> {
        match self {
            Self::Home => vec![Self::Home],
            Self::History | Self::Themes => vec![Self::Home, self.clone()],
            Self::Theme { theme_id, section } => {
                let root = Self::Theme {
                    theme_id: theme_id.clone(),
                    section: ShellThemeSection::Overview,
                };
                if *section == ShellThemeSection::Overview {
                    vec![Self::Home, Self::Themes, root]
                } else {
                    vec![Self::Home, Self::Themes, root, self.clone()]
                }
            }
            Self::MyNav1(MyNav1Section::Overview) => {
                vec![Self::Home, Self::MyNav1(MyNav1Section::Overview)]
            }
            Self::MyNav1(MyNav1Section::Settings) => vec![
                Self::Home,
                Self::MyNav1(MyNav1Section::Overview),
                Self::MyNav1(MyNav1Section::Settings),
            ],
            Self::MyNav2(MyNav2Section::Overview) => {
                vec![Self::Home, Self::MyNav2(MyNav2Section::Overview)]
            }
            Self::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }) => vec![
                Self::Home,
                Self::MyNav2(MyNav2Section::Overview),
                Self::MyNav2(MyNav2Section::Explorer {
                    selected_item: None,
                }),
            ],
            Self::MyNav2(MyNav2Section::Explorer {
                selected_item: Some(_),
            }) => vec![
                Self::Home,
                Self::MyNav2(MyNav2Section::Overview),
                Self::MyNav2(MyNav2Section::Explorer {
                    selected_item: None,
                }),
                self.clone(),
            ],
        }
    }

    /// Parse a canonical omnibar address (or supported shorthand) into a [`TemplateRoute`].
    ///
    /// # Errors
    ///
    /// Returns a human-readable diagnostic describing valid route forms when `input` does not match.
    pub fn parse(input: &str) -> Result<Self, String> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err("Route address cannot be empty.".to_owned());
        }
        let normalized = strip_optional_cli_prefix(trimmed);
        let lower = normalized.to_ascii_lowercase();

        match lower.as_str() {
            "home" => return Ok(Self::Home),
            "history" => return Ok(Self::History),
            "themes" => return Ok(Self::Themes),
            "my-nav-1" => return Ok(Self::MyNav1(MyNav1Section::Overview)),
            "my-nav-2" => return Ok(Self::MyNav2(MyNav2Section::Overview)),
            _ => {}
        }

        if let Some(rest) = lower.strip_prefix("my-nav-1/") {
            return MyNav1Section::parse_cli(rest)
                .map(Self::MyNav1)
                .ok_or_else(|| {
                    format!(
                        "Unknown My Nav 1 section `{rest}`. Expected: my-nav-1/overview or my-nav-1/settings."
                    )
                });
        }

        if let Some(rest_lower) = lower.strip_prefix("my-nav-2/") {
            if rest_lower == "overview" {
                return Ok(Self::MyNav2(MyNav2Section::Overview));
            }
            if rest_lower == "explorer" {
                return Ok(Self::MyNav2(MyNav2Section::Explorer {
                    selected_item: None,
                }));
            }
            if let Some(item_lower) = rest_lower.strip_prefix("explorer/") {
                let item = preserve_case_tail(normalized, item_lower.len());
                if Self::is_valid_item_slug(&item) {
                    return Ok(Self::MyNav2(MyNav2Section::Explorer {
                        selected_item: Some(item),
                    }));
                }
                return Err(format!(
                    "Invalid explorer item slug `{item}`. Slugs must be non-empty and contain no whitespace or path separators."
                ));
            }
            return Err(format!(
                "Unknown My Nav 2 section `{rest_lower}`. Expected: my-nav-2/overview, my-nav-2/explorer, or my-nav-2/explorer/<item>."
            ));
        }

        if let Some(rest) = lower.strip_prefix("themes/") {
            let mut parts = rest.split('/');
            let Some(raw_id) = parts.next().filter(|part| !part.is_empty()) else {
                return Ok(Self::Themes);
            };
            let theme_id = raw_id
                .parse::<ShellThemeId>()
                .map_err(|error| format!("Invalid theme slug `{raw_id}`: {error}"))?;
            let section = match parts.next() {
                None => ShellThemeSection::Overview,
                Some(raw_section) => ShellThemeSection::parse_cli(raw_section).ok_or_else(|| {
                    format!(
                        "Unknown theme section `{raw_section}`. Expected: overview, palette, syntax, typography, or json."
                    )
                })?,
            };
            if parts.next().is_some() {
                return Err(format!(
                    "Too many path segments in theme route `{normalized}`."
                ));
            }
            return Ok(Self::Theme { theme_id, section });
        }

        Err(format!(
            "Unrecognized route `{trimmed}`. Try: home, history, themes, my-nav-1/overview, my-nav-1/settings, my-nav-2/overview, my-nav-2/explorer, or my-nav-2/explorer/<item>."
        ))
    }

    /// Resolve a user-entered Omnibar query against routes and known explorer item keys.
    #[must_use]
    pub fn resolve_omnibar(
        query: &str,
        known_explorer_items: &[&str],
    ) -> ShellOmnibarResolution<Self> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return ShellOmnibarResolution::NoOp;
        }
        match Self::parse(trimmed) {
            Ok(route) => ShellOmnibarResolution::Navigate(route),
            Err(error) => {
                if let Some(exact) = known_explorer_items
                    .iter()
                    .find(|item| item.eq_ignore_ascii_case(trimmed))
                {
                    return ShellOmnibarResolution::Navigate(Self::MyNav2(
                        MyNav2Section::Explorer {
                            selected_item: Some((*exact).to_owned()),
                        },
                    ));
                }
                let lower = trimmed.to_ascii_lowercase();
                if let Some(partial) = known_explorer_items
                    .iter()
                    .find(|item| item.to_ascii_lowercase().contains(&lower))
                {
                    return ShellOmnibarResolution::Navigate(Self::MyNav2(
                        MyNav2Section::Explorer {
                            selected_item: Some((*partial).to_owned()),
                        },
                    ));
                }
                ShellOmnibarResolution::Error(error)
            }
        }
    }
}

impl fmt::Display for TemplateRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonical_address())
    }
}

impl FromStr for TemplateRoute {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

fn strip_optional_cli_prefix(trimmed: &str) -> &str {
    let mut current = trimmed;
    for prefix in ["teamy-rust-cli ", "gui open ", "gui "] {
        if current.len() >= prefix.len() && current[..prefix.len()].eq_ignore_ascii_case(prefix) {
            current = current[prefix.len()..].trim_start();
        }
    }
    for flag in ["--route ", "--route="] {
        if current.len() >= flag.len() && current[..flag.len()].eq_ignore_ascii_case(flag) {
            current = current[flag.len()..].trim_start();
        }
    }
    current.trim_matches('/')
}

fn preserve_case_tail(original: &str, byte_len: usize) -> String {
    if original.len() >= byte_len {
        let start = original.len() - byte_len;
        if original.is_char_boundary(start) {
            return original[start..].to_owned();
        }
    }
    original.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_omnibar_addresses_round_trip_losslessly() {
        let routes = [
            TemplateRoute::Home,
            TemplateRoute::History,
            TemplateRoute::Themes,
            TemplateRoute::Theme {
                theme_id: ShellThemeId::azure_dark(),
                section: ShellThemeSection::Overview,
            },
            TemplateRoute::Theme {
                theme_id: ShellThemeId::teamy_slate(),
                section: ShellThemeSection::Palette,
            },
            TemplateRoute::Theme {
                theme_id: ShellThemeId::azure_light(),
                section: ShellThemeSection::Json,
            },
            TemplateRoute::MyNav1(MyNav1Section::Overview),
            TemplateRoute::MyNav1(MyNav1Section::Settings),
            TemplateRoute::MyNav2(MyNav2Section::Overview),
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }),
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: Some("alpha-widget".to_owned()),
            }),
            TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: Some("CamelCaseItem".to_owned()),
            }),
        ];

        for route in routes {
            let formatted = route.canonical_address();
            let parsed = TemplateRoute::parse(&formatted)
                .unwrap_or_else(|error| panic!("failed parsing `{formatted}`: {error}"));
            assert_eq!(parsed, route, "round-trip mismatch for `{formatted}`");
            assert_eq!(parsed.canonical_address(), formatted);
        }
    }

    #[test]
    fn omnibar_resolves_shorthand_known_items_and_rejects_unknown_routes() {
        assert_eq!(
            TemplateRoute::parse("my-nav-1"),
            Ok(TemplateRoute::MyNav1(MyNav1Section::Overview))
        );
        assert_eq!(
            TemplateRoute::parse("my-nav-2"),
            Ok(TemplateRoute::MyNav2(MyNav2Section::Overview))
        );
        assert_eq!(
            TemplateRoute::parse("teamy-rust-cli gui open --route my-nav-2/explorer/alpha-widget"),
            Ok(TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: Some("alpha-widget".to_owned()),
            }))
        );
        assert_eq!(
            TemplateRoute::resolve_omnibar("alpha-widget", &["alpha-widget", "beta-service"]),
            ShellOmnibarResolution::Navigate(TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: Some("alpha-widget".to_owned()),
            }))
        );
        let _ = TemplateRoute::parse("my-nav-2/explorer/bad/path").unwrap_err();
        let _ = TemplateRoute::parse("nonexistent-route").unwrap_err();
        assert_eq!(
            TemplateRoute::resolve_omnibar("   ", &[]),
            ShellOmnibarResolution::NoOp
        );
    }

    #[test]
    fn hierarchy_anchors_at_home_for_nested_routes() {
        let item_route = TemplateRoute::MyNav2(MyNav2Section::Explorer {
            selected_item: Some("alpha-widget".to_owned()),
        });
        assert_eq!(
            item_route.hierarchy(),
            vec![
                TemplateRoute::Home,
                TemplateRoute::MyNav2(MyNav2Section::Overview),
                TemplateRoute::MyNav2(MyNav2Section::Explorer {
                    selected_item: None,
                }),
                item_route,
            ]
        );
    }
}
