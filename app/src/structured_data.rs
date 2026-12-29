//! Public page identity, serialized once at startup. Never include account data.

use crate::{AppState, views};
use maud::{Markup, PreEscaped, html};
use serde_json::{Value, json};
use std::collections::HashMap;

/// JSON in a script is raw text: HTML entities would corrupt it, while an
/// unescaped `<` could close the script element even inside a JSON string.
fn script(value: Value) -> Markup {
    html! { script type="application/ld+json" { (PreEscaped(value.to_string().replace('<', "\\u003c"))) } }
}

pub fn build(state: &AppState) -> HashMap<String, Markup> {
    let origin = state.cfg.site_url.trim_end_matches('/');
    let publisher = publisher(origin);
    let publisher_id = json!({"@id": format!("{origin}/#publisher")});
    let website = json!({
        "@type": "WebSite", "@id": format!("{origin}/#website"),
        "name": views::SITE_NAME, "description": views::SITE_DESCRIPTION,
        "url": format!("{origin}/"), "inLanguage": "en", "publisher": publisher_id,
        "about": {"@type": "Thing", "name": "Omarchy", "url": "https://omarchy.org/"}
    });
    let mut pages = HashMap::new();
    let mut add = |path: &str, kind: &str, title: &str, description: &str, extra: Value| {
        let url = format!("{origin}{path}");
        let mut page = json!({
            "@type": kind, "@id": format!("{url}#page"),
            "name": title, "description": description, "url": url,
            "isPartOf": {"@id": format!("{origin}/#website")},
            "publisher": publisher_id, "inLanguage": "en"
        });
        page.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        pages.insert(
            path.to_string(),
            script(json!({
                "@context": "https://schema.org", "@graph": [publisher, website, page]
            })),
        );
    };
    add("/", "WebPage", views::SITE_NAME, views::SITE_DESCRIPTION, json!({}));
    for &(path, title, description) in views::legal::PAGES {
        add(path, "WebPage", title, description, json!({}));
    }
    for &(path, title, description) in views::company::PAGES {
        let kind = if path == "/about" { "AboutPage" } else { "ContactPage" };
        add(path, kind, title, description, json!({"mainEntity": publisher_id}));
    }
    {
        use crate::shortcuts::{DESCRIPTION, PATH, TITLE, UPDATED};
        let url = format!("{origin}{PATH}");
        add(
            PATH,
            "WebPage",
            TITLE,
            DESCRIPTION,
            json!({
                "dateModified": UPDATED,
                "breadcrumb": {"@type": "BreadcrumbList", "itemListElement": [
                    {"@type": "ListItem", "position": 1, "name": views::SITE_NAME, "item": format!("{origin}/")},
                    {"@type": "ListItem", "position": 2, "name": "Omarchy shortcuts", "item": url}
                ]},
                "mainEntity": {
                    "@type": "WebApplication", "name": "Omarchy shortcut checker", "url": url,
                    "description": DESCRIPTION, "applicationCategory": "UtilitiesApplication",
                    "operatingSystem": "Any", "browserRequirements": "Requires JavaScript",
                    "isAccessibleForFree": true, "publisher": publisher_id,
                    "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"}
                }
            }),
        );
    }
    #[cfg(feature = "blog")]
    {
        add("/blog", "Blog", crate::blog::TITLE, crate::blog::DESCRIPTION, json!({}));
        for post in &state.blog.posts {
            add(
                &post.path,
                "BlogPosting",
                &post.title,
                &post.description,
                json!({
                    "headline": post.title, "datePublished": post.date.to_string(),
                    "dateModified": post.modified.to_string(),
                    "author": author(&post.author, origin),
                    "mainEntityOfPage": format!("{origin}{}", post.path),
                    "image": format!("{origin}/og{}.png", post.path)
                }),
            );
        }
    }
    #[cfg(feature = "docs")]
    for doc in std::iter::once(&state.docs.welcome).chain(&state.docs.pages) {
        add(&doc.path, "TechArticle", &doc.title, &doc.description, json!({"headline": doc.title}));
    }
    pages
}

/// Posts are signed by the publication or by a named person.
#[cfg(feature = "blog")]
fn author(name: &str, origin: &str) -> Value {
    if name == views::SITE_NAME {
        json!({"@type": "Organization", "@id": format!("{origin}/#publisher"), "name": name})
    } else {
        json!({"@type": "Person", "name": name})
    }
}

/// The publication itself. Omarchy is only the subject: never describe the site as the
/// distribution's official home, and add only real `sameAs` profiles.
fn publisher(origin: &str) -> Value {
    json!({
        "@type": "Organization", "@id": format!("{origin}/#publisher"),
        "name": views::SITE_NAME, "description": views::SITE_DESCRIPTION,
        "url": format!("{origin}/"), "email": views::legal::CONTACT_EMAIL,
        "parentOrganization": {"@type": "Organization", "name": views::legal::COMPANY, "url": views::legal::COMPANY_URL}
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_round_trips_without_html_entities_or_script_breakouts() {
        let value = json!({"name": "Quotes \" & </ScRiPt><script>alert(1)</script>\n雪"});
        let html = script(value.clone()).into_string();
        let raw =
            html.strip_prefix("<script type=\"application/ld+json\">").unwrap().strip_suffix("</script>").unwrap();
        assert!(!raw.contains('<'));
        assert!(!raw.contains("&quot;"));
        assert_eq!(serde_json::from_str::<Value>(raw).unwrap(), value);
    }
}
