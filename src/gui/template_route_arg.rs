//! Validated CLI argument type for `--route <address>` on the `gui open` subcommand.

use super::my_nav1_section::MyNav1Section;
use super::my_nav2_section::MyNav2Section;
use super::template_route::TemplateRoute;
use arbitrary::Arbitrary;
use arbitrary::Unstructured;
use cloud_terrastodon_ui_shell::shell_theme_id::ShellThemeId;
use cloud_terrastodon_ui_shell::shell_theme_section::ShellThemeSection;
use facet::Facet;
use std::fmt;
use std::str::FromStr;

/// Validated route CLI argument that parses during argument construction and formats losslessly.
#[derive(Clone, Debug, Default, Eq, Facet, PartialEq)]
#[facet(opaque, proxy = String)]
pub struct TemplateRouteArg(TemplateRoute);

impl TemplateRouteArg {
    #[must_use]
    pub const fn new(route: TemplateRoute) -> Self {
        Self(route)
    }

    #[must_use]
    pub const fn as_route(&self) -> &TemplateRoute {
        &self.0
    }

    #[must_use]
    pub fn into_route(self) -> TemplateRoute {
        self.0
    }
}

impl TryFrom<String> for TemplateRouteArg {
    type Error = String;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        TemplateRoute::parse(&raw).map(Self)
    }
}

impl From<&TemplateRouteArg> for String {
    fn from(arg: &TemplateRouteArg) -> Self {
        arg.0.canonical_address()
    }
}

impl FromStr for TemplateRouteArg {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        TemplateRoute::parse(s).map(Self)
    }
}

impl fmt::Display for TemplateRouteArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.canonical_address())
    }
}

impl<'a> Arbitrary<'a> for TemplateRouteArg {
    fn arbitrary(u: &mut Unstructured<'a>) -> arbitrary::Result<Self> {
        let route = match u.int_in_range(0_u8..=7)? {
            0 => TemplateRoute::Home,
            1 => TemplateRoute::History,
            2 => TemplateRoute::Themes,
            3 => {
                let theme_id = match u.int_in_range(0_u8..=3)? {
                    0 => ShellThemeId::azure_light(),
                    1 => ShellThemeId::azure_dark(),
                    2 => ShellThemeId::teamy_slate(),
                    _ => ShellThemeId::high_contrast_dark(),
                };
                let section = match u.int_in_range(0_u8..=4)? {
                    0 => ShellThemeSection::Overview,
                    1 => ShellThemeSection::Palette,
                    2 => ShellThemeSection::Syntax,
                    3 => ShellThemeSection::Typography,
                    _ => ShellThemeSection::Json,
                };
                TemplateRoute::Theme { theme_id, section }
            }
            4 => TemplateRoute::MyNav1(MyNav1Section::arbitrary(u)?),
            5 => TemplateRoute::MyNav2(MyNav2Section::Overview),
            6 => TemplateRoute::MyNav2(MyNav2Section::Explorer {
                selected_item: None,
            }),
            _ => {
                let item = match u.int_in_range(0_u8..=4)? {
                    0 => "alpha-widget",
                    1 => "beta-service",
                    2 => "gamma-pipeline",
                    3 => "delta-archive",
                    _ => "epsilon-metric",
                };
                TemplateRoute::MyNav2(MyNav2Section::Explorer {
                    selected_item: Some(item.to_owned()),
                })
            }
        };
        Ok(Self(route))
    }
}
