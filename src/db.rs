//! Database preparation at start-up: the `posts` table and its seed story.

use crate::posts::Post;
use rullst::db::{Orm, RowSnapshot};

pub const SEED_TENANT: &str = "community";
pub const WELCOME_TITLE: &str = "Welcome to the Rullst Showcase";
const WELCOME_BODY: &str = "This story was saved with the Rullst ORM's Active Record API. Publish your own with the form above, open Nexus (/nexus) to edit stories with the sandbox credentials, or browse the same table in Studio (/studio).\n\nThe X-Tenant-ID header selects the tenant in this demo. A real application derives the tenant from an authenticated session and tests that one tenant cannot read another's rows.";

/// Titles of stories seeded by the 12.x showcase. They describe features that
/// v13 removed, so they are deleted from existing databases.
const RETIRED_SEED_TITLES: &[&str] = &[
    "Welcome to The Sovereign SaaS Blog & Publisher",
    "Architecture Deep Dive: The 5 Frontend Paradigms in Rullst",
];

/// Creates the table, removes retired seed stories and seeds the welcome story.
pub async fn prepare() -> Result<(), rullst_orm::Error> {
    let pool = Orm::pool()?;
    rullst::db::sqlx::query(
        "CREATE TABLE IF NOT EXISTS posts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            tenant_id TEXT NOT NULL,
            title TEXT NOT NULL,
            body TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;
    for title in RETIRED_SEED_TITLES {
        rullst::db::sqlx::query("DELETE FROM posts WHERE title = ?")
            .bind(*title)
            .execute(pool)
            .await?;
    }
    let seeded: i64 = rullst::db::sqlx::query_scalar(
        "SELECT COUNT(*) FROM posts WHERE title = ? AND tenant_id = ?",
    )
    .bind(WELCOME_TITLE)
    .bind(SEED_TENANT)
    .fetch_one(pool)
    .await?;
    if seeded == 0 {
        let mut welcome = Post {
            id: 0,
            tenant_id: SEED_TENANT.to_string(),
            title: WELCOME_TITLE.to_string(),
            body: WELCOME_BODY.to_string(),
            snapshot: RowSnapshot::default(),
        };
        welcome.save().await?;
    }
    Ok(())
}
