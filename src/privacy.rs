//! Public privacy information and notices at the point of collection.

use crate::layout::page;
use rullst::html;
use rullst::html::Markup;
use rullst::response::Html;

/// The cloud-AI opt-in shown next to the assistant's form.
pub fn render_ai_choice(form_id: &str) -> Markup {
    html! {
        <div class="showcase-ai-privacy copilot-cloud">
            <label>
                <input type="checkbox" name="cloud_ai" value="yes" form={form_id} autocomplete="off" />
                <span><strong>"Check this box to use cloud AI. "</strong>"Send my message to Groq or the configured AI provider (optional)."</span>
            </label>
            <span class="copilot-choice-help">"Unchecked = local replies. Avoid personal or confidential data. "
                <a href="/privacy#ai" target="_blank" rel="noopener noreferrer">"Privacy details"</a>
            </span>
        </div>
    }
}

/// `content` is one of the static notices in `templates/`.
fn notice(title: &str, active_route: &str, content: &'static str) -> Html<Markup> {
    let body = html! {
        <article class="card showcase-privacy-page">
            <h1>{title}</h1>
            {Markup::from_trusted(content)}
        </article>
    };
    page(title, active_route, body)
}

/// `GET /privacy`
pub async fn privacy_page() -> Html<Markup> {
    notice(
        "Privacy notice",
        "/privacy",
        include_str!("../templates/privacy.html"),
    )
}

/// `GET /cookies`
pub async fn cookies_page() -> Html<Markup> {
    notice(
        "Cookies & browser storage",
        "/cookies",
        include_str!("../templates/cookies.html"),
    )
}
