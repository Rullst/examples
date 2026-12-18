//! Repository pattern: SQL aggregation behind a repository, mapped to domain types.

use crate::layout::{intro, page};
use rullst::db::Orm;
use rullst::html;
use rullst::html::Markup;
use rullst::orm::Row;
use rullst::response::Html;

/// Publishing figures for one tenant.
#[derive(Debug, Clone, PartialEq)]
pub struct TenantAnalytics {
    pub tenant_id: String,
    pub stories: i64,
    pub characters: i64,
}

/// A story as the repository reads it, independent of the Active Record model.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryRecord {
    pub id: i64,
    pub tenant_id: String,
    pub title: String,
}

/// Read model over the `posts` table. It reads across tenants on purpose: in a
/// real application this view belongs to an administrator, not to visitors.
pub struct PostRepository;

impl PostRepository {
    pub async fn analytics_by_tenant() -> Result<Vec<TenantAnalytics>, rullst::orm::Error> {
        let rows = rullst::db::sqlx::query(
            "SELECT tenant_id, COUNT(*) AS stories, COALESCE(SUM(LENGTH(body)), 0) AS characters
             FROM posts GROUP BY tenant_id ORDER BY stories DESC, tenant_id",
        )
        .fetch_all(Orm::pool()?)
        .await?;
        rows.into_iter()
            .map(|row| {
                Ok(TenantAnalytics {
                    tenant_id: row.try_get("tenant_id")?,
                    stories: row.try_get("stories")?,
                    characters: row.try_get("characters")?,
                })
            })
            .collect()
    }

    pub async fn latest(limit: i64) -> Result<Vec<StoryRecord>, rullst::orm::Error> {
        let rows = rullst::db::sqlx::query(
            "SELECT id, tenant_id, title FROM posts ORDER BY id DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(Orm::pool()?)
        .await?;
        rows.into_iter()
            .map(|row| {
                Ok(StoryRecord {
                    id: row.try_get("id")?,
                    tenant_id: row.try_get("tenant_id")?,
                    title: row.try_get("title")?,
                })
            })
            .collect()
    }
}

const REPOSITORY_SOURCE: &str = r#"let rows = rullst::db::sqlx::query(
    "SELECT tenant_id, COUNT(*) AS stories, COALESCE(SUM(LENGTH(body)), 0) AS characters
     FROM posts GROUP BY tenant_id ORDER BY stories DESC, tenant_id",
)
.fetch_all(Orm::pool()?)
.await?;
rows.into_iter()
    .map(|row| Ok(TenantAnalytics {
        tenant_id: row.try_get("tenant_id")?,
        stories: row.try_get("stories")?,
        characters: row.try_get("characters")?,
    }))
    .collect()"#;

fn failure(error: &rullst::orm::Error) -> Markup {
    tracing::warn!(%error, "repository query failed");
    html! { <p class="result result-bad">"The query failed; the error was logged."</p> }
}

/// `GET /posts/repository`
pub async fn repository_page() -> Html<Markup> {
    let analytics = match PostRepository::analytics_by_tenant().await {
        Ok(rows) => html! {
            <table class="data-table">
                <thead><tr><th>Tenant</th><th>Stories</th><th>Characters</th></tr></thead>
                <tbody>
                    @for row in &rows {
                        <tr><td>{&row.tenant_id}</td><td>{row.stories}</td><td>{row.characters}</td></tr>
                    }
                </tbody>
            </table>
        },
        Err(error) => failure(&error),
    };
    let latest = match PostRepository::latest(20).await {
        Ok(rows) => html! {
            <table class="data-table">
                <thead><tr><th>ID</th><th>Tenant</th><th>Title</th></tr></thead>
                <tbody>
                    @for row in &rows {
                        <tr><td>"#" {row.id}</td><td>{&row.tenant_id}</td><td>{&row.title}</td></tr>
                    }
                </tbody>
            </table>
        },
        Err(error) => failure(&error),
    };
    let body = html! {
        {intro("Repository queries", "rullst-orm", "tag-orm", html! {
            <p>
                "Active Record suits create, read, update and delete on one model. Reports and read models
                belong in a repository: ordinary parameterized SQL through the ORM's SQLx pool, mapped by hand
                to domain types with " <code>"rullst::orm::Row"</code> "."
            </p>
        })}
        <section class="card">
            <h2 class="card-title">"Stories per tenant"</h2>
            {analytics}
            <details>
                <summary>"The repository method"</summary>
                <pre class="code-block">{REPOSITORY_SOURCE}</pre>
            </details>
        </section>
        <section class="card">
            <h2 class="card-title">"Latest 20 rows of the posts table"</h2>
            {latest}
            <p class="note">
                "Indexes are added by reviewed migrations; check the query plan with " <code>EXPLAIN</code>
                " on the database you deploy."
            </p>
        </section>
    };
    page("Repository queries", "/posts/repository", body)
}
