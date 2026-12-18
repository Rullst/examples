//! The page shell shared by every public showcase page.

use crate::showcase_nav::{render_showcase_footer, render_showcase_nav};
use rullst::html;
use rullst::html::Markup;
use rullst::response::Html;

/// Wraps a page body in the document head, navigation and footer.
pub fn page(title: &str, active_route: &str, body: Markup) -> Html<Markup> {
    Html(html! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover" />
                <meta name="htmx-config" content={r#"{"historyCacheSize":0}"#} />
                <title>{title} " · Rullst Showcase"</title>
                <link rel="icon" type="image/png" href="/static/rullst.png" />
                <link rel="manifest" href="/manifest.webmanifest" />
                <link rel="stylesheet" href="/static/showcase.css" />
                <script src="/static/htmx.js"></script>
            </head>
            <body hx-history="false">
                {render_showcase_nav(active_route)}
                <main class="container">{body}</main>
                {render_showcase_footer()}
            </body>
        </html>
    })
}

/// A titled card with a crate tag, used as the first block of each demo page.
pub fn intro(title: &str, tag: &str, tag_class: &str, lead: Markup) -> Markup {
    html! {
        <section class="card">
            <h1 class="card-title">{title} <span class={format!("feature-tag {tag_class}")}>{tag}</span></h1>
            <div class="lead">{lead}</div>
        </section>
    }
}
