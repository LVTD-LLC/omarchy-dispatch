use maud::{Markup, html};
use uuid::Uuid;

/// The weekly email form, on the homepage and after every article. Use it once per page.
pub fn signup() -> Markup {
    fields("", None)
}

fn fields(email: &str, error: Option<&str>) -> Markup {
    html! {
        form class="dispatch-signup" method="post" action="/newsletter" {
            label for="dispatch-email" { "Get the weekly dispatch" }
            @if let Some(error) = error { p id="dispatch-error" class="dispatch-error" role="alert" { (error) } }
            div class="dispatch-fields" {
                input id="dispatch-email" name="email" type="email" autocomplete="email" placeholder="you@example.com" value=(email)
                    aria-invalid=[error.map(|_| "true")] aria-describedby=[error.map(|_| "dispatch-error")] required;
                button type="submit" { "Subscribe" }
            }
            div hidden { label { "Leave this empty" input name="website" tabindex="-1" autocomplete="off"; } }
            small { "One email a week. Confirm your address to join." }
        }
    }
}

fn panel(title: &str, body: Markup) -> Markup {
    html! { section class="blog-signup dispatch-panel" { h1 { (title) } (body) } }
}

pub fn form(email: &str, error: Option<&str>) -> Markup {
    panel(
        "One email a week",
        html! {
            p { "What people are building, customizing and sharing with Omarchy." }
            (fields(email, error))
        },
    )
}

pub fn check_inbox() -> Markup {
    panel(
        "Check your inbox",
        html! {
            p { "We sent you a link to confirm your address. The weekly dispatch starts after you click it." }
            p { "Nothing after a few minutes? Check your spam folder. If you already subscribed, you're all set." }
            p { a href="/blog" { "Read the latest articles" } }
        },
    )
}

pub fn confirm(subscriber: Uuid, error: Option<&str>) -> Markup {
    panel(
        "Confirm your subscription",
        html! {
            p { "One click and the weekly dispatch is yours." }
            @if let Some(error) = error { p class="dispatch-error" role="alert" { (error) } }
            form class="dispatch-fields" method="post" action={ (crate::newsletter::CONFIRM_PATH) "/" (subscriber) } {
                button type="submit" { "Confirm subscription" }
            }
        },
    )
}

pub fn confirmed() -> Markup {
    panel(
        "You're subscribed",
        html! {
            p { "The next dispatch goes to your inbox. Every email has an unsubscribe link." }
            p { a href="/blog" { "Read the latest articles" } }
        },
    )
}
