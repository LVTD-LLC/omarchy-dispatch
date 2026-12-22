//! About and Contact. Search engines and AI assistants read these pages to check that a
//! real business stands behind the product before recommending it, so replace every
//! bracketed placeholder with concrete, true details before launch. Sections about
//! accounts and payments appear only when their Cargo feature is enabled.

use super::SITE_NAME;
use super::legal::{COMPANY, CONTACT_EMAIL};
use maud::{Markup, html};

/// The person or team behind the product, named on the About page and in structured data.
pub const FOUNDER: &str = "Rasul Kireev";
/// Where the business is based, e.g. "Austin, Texas, USA".
pub const LOCATION: &str = "the United States";
/// Public company pages, listed in the sitemap and IndexNow.
pub const PAGES: &[(&str, &str, &str)] = &[
    (
        "/about",
        "About",
        "Who runs Omarchy Dispatch, an independent publication about the Omarchy Linux distribution, and how to send a correction.",
    ),
    (
        "/contact",
        "Contact",
        "Email Omarchy Dispatch with a project to cover, a correction, a privacy request or a security report.",
    ),
];
pub const PATHS: [&str; 2] = [PAGES[0].0, PAGES[1].0];

fn email_link() -> Markup {
    html! { a href={ "mailto:" (CONTACT_EMAIL) } { (CONTACT_EMAIL) } }
}

pub fn about() -> Markup {
    html! {
        section class="page legal" {
            h1 { "About " (SITE_NAME) }
            div class="prose" {
                p {
                    (SITE_NAME) " is an independent publication about Omarchy, the Linux distribution created by David "
                    "Heinemeier Hansson. It covers what people build, customize and share with it."
                }
                h2 { "Who runs it" }
                p {
                    (FOUNDER) " runs " (SITE_NAME) ". It is published by " (COMPANY) ", a software company in " (LOCATION) "."
                }
                p {
                    "We are not part of the Omarchy project or 37signals, and neither of them endorses this site. For the "
                    "official site, manual and downloads, go to " a href="https://omarchy.org/" { "omarchy.org" } "."
                }
                h2 { "What you will find here" }
                ul {
                    li { "Community projects, desktop setups and tools, with links to the people who made them." }
                    li { "Guides to using and customizing Omarchy that name the version they were checked against." }
                }
                h2 { "Corrections" }
                p {
                    "Omarchy changes quickly, so some details will go out of date. If you spot a mistake, or we covered your "
                    "work and something is wrong or missing credit, email " (email_link()) "."
                }
            }
        }
    }
}

pub fn contact() -> Markup {
    html! {
        section class="page legal" {
            h1 { "Contact " (SITE_NAME) }
            div class="prose" {
                p {
                    (SITE_NAME) " is published by " (COMPANY) " in " (LOCATION) ". The best way to reach us is email: "
                    (email_link()) "."
                }
                h2 { "What to email us about" }
                ul {
                    li {
                        strong { "Something to cover. " }
                        "A theme, plugin, tool, setup or write-up you made or found. Please include a link to the original."
                    }
                    li {
                        strong { "Corrections and credit. " }
                        "Tell us which page is wrong and, if you can, where the right answer is documented."
                    }
                    @if cfg!(feature = "auth") {
                        li {
                            strong { "Account help. " }
                            "Trouble signing in, verifying your email or using a feature. Write from the address on your "
                            "account so we can find it quickly."
                        }
                    }
                    li {
                        strong { "Privacy requests. " }
                        "Access, correct, export or delete your personal data, as described in the "
                        a href="/privacy" { "privacy policy" } "."
                    }
                    li {
                        strong { "Security reports. " }
                        "If you find a vulnerability, email the details privately and we will work with you on a fix "
                        "before anything is disclosed."
                    }
                    li { strong { "Anything else. " } "Questions about the site, the newsletter or the feed." }
                }
                h2 { "Policies" }
                p {
                    "The " a href="/terms" { "terms of service" } " and " a href="/privacy" { "privacy policy" }
                    " explain how " (SITE_NAME) " works and how we handle your data."
                }
            }
        }
    }
}
