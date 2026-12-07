//! The site's navigation: the sidebar groups, and the previous and next page
//! for each page. Both come from one ordered list, so the sidebar and the pager
//! always agree.

use serde::Serialize;

use crate::SITE_URL;

/// The social preview image, as the build copies it (the same path as Ignite's).
const OG_IMAGE: &str = "/build/resources/images/og-image.jpg";

/// A link is true when it exists, so `@if ($pager.prev)` reads an `Option<Link>`.
#[derive(Debug, Clone, Serialize, propel_macros::Truthy)]
pub struct Link {
    pub href: String,
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct Group {
    pub heading: String,
    pub links: Vec<Link>,
}

#[derive(Debug, Serialize)]
pub struct Pager {
    pub prev: Option<Link>,
    pub next: Option<Link>,
    /// True when there is a previous or a next page, so the layout shows the bar.
    pub visible: bool,
}

/// Every page in the sidebar, in order. Previous and next follow this order.
fn groups() -> Vec<Group> {
    let group = |heading: &str, links: &[(&str, &str)]| Group {
        heading: heading.into(),
        links: links
            .iter()
            .map(|(href, label)| Link {
                href: (*href).into(),
                label: (*label).into(),
            })
            .collect(),
    };

    vec![
        group(
            "Getting started",
            &[("/", "Home"), ("/docs/install", "Installation")],
        ),
        group(
            "Using Mission Control",
            &[
                ("/docs/admin", "The admin"),
                ("/docs/writing", "Writing"),
                ("/docs/media", "Media"),
                ("/docs/users", "Users"),
                ("/docs/settings", "Settings"),
            ],
        ),
        group(
            "Themes",
            &[
                ("/docs/themes", "Theme structure"),
                ("/docs/template-hierarchy", "Template hierarchy"),
                ("/docs/theme-supports", "Theme supports"),
                ("/docs/child-themes", "Child themes"),
            ],
        ),
        group(
            "Plugins",
            &[
                ("/docs/plugins", "Plugin handbook"),
                ("/docs/plugin-manifest", "The manifest"),
                ("/docs/plugin-api", "The plugin API"),
                ("/docs/plugin-migrations", "Migrations"),
                ("/docs/hooks", "Hook reference"),
                ("/docs/rest-api", "REST API"),
            ],
        ),
    ]
}

/// The title of the page at `path`, or `None` when the sidebar does not list it.
pub fn title(path: &str) -> Option<String> {
    groups()
        .into_iter()
        .flat_map(|group| group.links)
        .find(|link| link.href == path)
        .map(|link| link.label)
}

/// The address of every page in the sidebar, in order. The sitemap lists them.
pub fn paths() -> Vec<String> {
    groups()
        .into_iter()
        .flat_map(|group| group.links)
        .map(|link| link.href)
        .collect()
}

/// The context of every documentation page. The layout reads `title`, `nav` and
/// `pager` as top-level fields, because a compiled view reads each field as
/// `ctx.field`.
#[derive(Debug, Serialize)]
pub struct DocPage {
    pub title: String,
    pub nav: Vec<Group>,
    pub pager: Pager,
    /// The page's absolute address, for the canonical and Open Graph URLs.
    pub canonical: String,
    /// The absolute address of the social preview image.
    pub og_image: String,
}

impl DocPage {
    /// `path` is the page's address. Only pages in the sidebar get a previous
    /// and a next link.
    pub fn new(path: &str, title: &str) -> Self {
        let nav = groups();
        let links: Vec<Link> = nav.iter().flat_map(|group| group.links.clone()).collect();
        let index = links.iter().position(|link| link.href == path);

        let prev = index
            .and_then(|i| i.checked_sub(1))
            .map(|i| links[i].clone());
        let next = index.and_then(|i| links.get(i + 1).cloned());
        let pager = Pager {
            visible: prev.is_some() || next.is_some(),
            prev,
            next,
        };

        // The error page has no address of its own, so its canonical is the home.
        let canonical = if path.is_empty() {
            format!("{SITE_URL}/")
        } else {
            format!("{SITE_URL}{path}")
        };

        DocPage {
            title: title.into(),
            nav,
            pager,
            canonical,
            og_image: format!("{SITE_URL}{OG_IMAGE}"),
        }
    }
}
