use crate::blog::{Blog, Post};
use maud::{Markup, html};

pub fn index(blog: &Blog) -> Markup {
    html! {
        section class="page blog" {
            header class="blog-heading" {
                h1 { (crate::blog::TITLE) }
                p class="lede" { (crate::blog::DESCRIPTION) }
                a class="blog-feed" href="/blog/rss.xml" { "Subscribe via RSS" }
            }
            @if blog.posts.is_empty() {
                p class="muted" { "The first post is on its way." }
            }
            @for post in &blog.posts {
                article class="blog-entry" {
                    (byline(post))
                    h2 { a href=(post.path) { (post.title) } }
                    p class="muted" { (post.description) }
                    a class="blog-read" href=(post.path) aria-label={ "Read " (post.title) } { "Read article →" }
                }
            }
        }
    }
}

/// The newest posts, for the homepage.
pub fn latest(blog: &Blog) -> Markup {
    html! {
        @if !blog.posts.is_empty() {
            section class="dispatch-latest" aria-labelledby="latest" {
                h2 id="latest" { "Latest" }
                @for post in blog.posts.iter().take(3) {
                    article {
                        h3 { a href=(post.path) { (post.title) } }
                        p class="muted" { (post.description) }
                    }
                }
            }
        }
    }
}

pub fn article(post: &Post) -> Markup {
    html! {
        article class="page blog" {
            a class="blog-back" href="/blog" { "← All posts" }
            header class="blog-heading" {
                (byline(post))
                h1 { (post.title) }
                p class="lede" { (post.description) }
            }
            div class="prose" { (&post.body) }
            aside class="blog-signup" aria-label="Weekly email" {
                p { "Omarchy Dispatch is an independent weekly about what people are building and customizing with Omarchy." }
                (super::newsletter::signup())
            }
            footer class="blog-end" {
                a href="/blog" { "← All posts" }
                a href="/blog/rss.xml" { "Subscribe via RSS" }
            }
        }
    }
}

fn byline(post: &Post) -> Markup {
    html! {
        p class="blog-meta" {
            time datetime=(post.date) { (post.display_date) }
            " · " (post.author)
        }
    }
}
