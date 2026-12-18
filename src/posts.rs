//! Home page: the showcase overview and the Active Record stories demo.

use crate::layout::page;
use crate::showcase_nav::{DEMO_PAGES, RULLST_VERSION};
use rullst::HtmxRequest;
use rullst::db::{Nexus, Orm, RowSnapshot};
use rullst::extract::{Extension, Form};
use rullst::html;
use rullst::html::Markup;
use rullst::response::{Html, IntoResponse, Redirect, Response};
use rullst::security::CsrfToken;

/// Most stories kept in the public sandbox; older ones are deleted on publish.
pub const MAX_STORIES: i64 = 50;
const MAX_TITLE_CHARS: usize = 120;
const MAX_BODY_CHARS: usize = 5000;

/// A story. `global_scope` limits every query to the request's tenant.
#[derive(Debug, Clone, Orm, Nexus)]
#[orm(table = "posts", global_scope = "apply_tenant_scope")]
#[nexus(label = "Stories", icon = "📝")]
pub struct Post {
    #[nexus(hidden, readonly)]
    pub id: i32,
    #[nexus(label = "Tenant ID")]
    pub tenant_id: String,
    pub title: String,
    #[nexus(label = "Content", kind = "textarea")]
    pub body: String,
    #[sqlx(skip)]
    pub snapshot: RowSnapshot,
}

impl PostQueryBuilder {
    pub fn apply_tenant_scope(self) -> Self {
        match rullst::multitenant::current_tenant_id() {
            Some(tenant) => self.where_eq("tenant_id", tenant),
            None => self,
        }
    }
}

#[derive(serde::Deserialize)]
pub struct CreatePostForm {
    pub title: String,
    pub body: String,
}

async fn latest_posts() -> Vec<Post> {
    match Post::query().order_by_desc("id").limit(20).get().await {
        Ok(posts) => posts,
        Err(error) => {
            tracing::warn!(%error, "could not load stories");
            Vec::new()
        }
    }
}

fn story_list(posts: &[Post]) -> Markup {
    html! {
        <div id="story-list" class="stack">
            @if posts.is_empty() {
                <p class="empty-state">No stories in this tenant yet. Publish the first one above.</p>
            }
            @for post in posts {
                <article class="story">
                    <header class="story-header">
                        <h3>{&post.title}</h3>
                        <span class="pill">"Tenant: " {&post.tenant_id}</span>
                    </header>
                    <p class="story-body">{&post.body}</p>
                </article>
            }
        </div>
    }
}

fn overview() -> Markup {
    html! {
        <section class="card">
            <h1 class="card-title">"Rullst " {RULLST_VERSION} " showcase"</h1>
            <p class="lead">
                "Every page of this application runs on Rullst " {RULLST_VERSION} ", the first release candidate
                of 13.1. It is server-rendered with the " <code>"html!"</code> " macro and htmx, stores its data
                in SQLite through the Rullst ORM, and is served by Rullst's " <code>Server</code> ", which applies
                the CSRF check, the secure headers and, in staging and production, the WAF to every request."
            </p>
            <ul class="feature-list">
                @for demo in DEMO_PAGES {
                    <li><a href={demo.path}>{demo.label}</a> <span>{demo.summary}</span></li>
                }
                <li><a href="/nexus">"🛡️ Nexus"</a> <span>"The admin panel generated from the Story model (sandbox credentials above)."</span></li>
                <li><a href="/studio">"🚀 Studio"</a> <span>"The developer control room: database browser, security and runtime telemetry."</span></li>
            </ul>
            <p class="note">
                "Payment and AI demos use the providers' offline mock mode, so no payment is made and no
                text is sent to a provider; the assistant in the corner uses a cloud model only when you tick
                its cloud box and the deployment configures a key."
            </p>
        </section>
    }
}

/// `GET /`: the overview and the stories form.
pub async fn index(Extension(csrf_token): Extension<CsrfToken>) -> Html<Markup> {
    let posts = latest_posts().await;
    let body = html! {
        {overview()}
        <section class="card">
            <h2 class="card-title">"Stories " <span class="feature-tag tag-orm">"rullst-orm · Active Record"</span></h2>
            <p class="muted">
                "The form posts with htmx; " <code>"Post::save()"</code> " inserts the row and the handler answers
                with the refreshed list fragment. Without JavaScript the same form posts normally and redirects."
            </p>
            <form method="post" action="/posts" hx-post="/posts" hx-target="#story-list" hx-swap="outerHTML" class="form-panel">
                <input type="hidden" name="_token" value={csrf_token.as_str()} />
                <p class="note">
                    "This is a public sandbox: stories are visible to every visitor and to the sandbox
                    administrators, and only the latest " {MAX_STORIES} " are kept. Use fictional content. "
                    <a href="/privacy">How your data is used</a>
                </p>
                <label for="story-title">Title</label>
                <input id="story-title" type="text" name="title" placeholder="e.g. Shipping a Rust web app" required maxlength="120" />
                <label for="story-body">Content</label>
                <textarea id="story-body" name="body" rows="4" placeholder="Write your story here..." required maxlength="5000"></textarea>
                <button type="submit" class="btn">Publish story</button>
            </form>
        </section>
        <section class="card">
            <h2 class="card-title">"Latest stories"</h2>
            {story_list(&posts)}
        </section>
    };
    page("Stories", "/", body)
}

/// `POST /posts`: saves a story with Active Record and keeps the newest 50.
pub async fn store(htmx: HtmxRequest, Form(form): Form<CreatePostForm>) -> Response {
    let title: String = form.title.trim().chars().take(MAX_TITLE_CHARS).collect();
    let body: String = form.body.trim().chars().take(MAX_BODY_CHARS).collect();
    if !title.is_empty() && !body.is_empty() {
        let tenant_id =
            rullst::multitenant::current_tenant_id().unwrap_or_else(|| "community".to_string());
        let mut post = Post {
            id: 0,
            tenant_id,
            title,
            body,
            snapshot: RowSnapshot::default(),
        };
        match post.save().await {
            Ok(_) => prune_old_stories().await,
            Err(error) => tracing::warn!(%error, "could not save a story"),
        }
    }
    if htmx.is_htmx {
        story_list(&latest_posts().await).into_response()
    } else {
        Redirect::to("/").into_response()
    }
}

async fn prune_old_stories() {
    let Ok(pool) = Orm::pool() else { return };
    let pruned = rullst::db::sqlx::query(
        "DELETE FROM posts WHERE id NOT IN (SELECT id FROM posts ORDER BY id DESC LIMIT ?)",
    )
    .bind(MAX_STORIES)
    .execute(pool)
    .await;
    if let Err(error) = pruned {
        tracing::warn!(%error, "could not prune old stories");
    }
}
