use rullst::db::{async_trait, schema::Migration};

pub struct UpdateShowcaseVersions;

/// Version tags written by `m20260919000000_refresh_showcase`, keyed by project URL,
/// with the tags for the Rullst release each application now runs. The Framework
/// Showcase (`https://showcase.rullst.win`) is updated by
/// `m20261218000000_update_framework_showcase_version`.
const VERSION_TAGS: [(&str, &str, &str); 4] = [
    (
        "https://rullst.win/",
        "Rust, Rullst v13.0.0-rc.2, Web framework",
        "Rust, Rullst v13.1.0-rc.1, Web framework",
    ),
    (
        "https://lms.rullst.win",
        "Rust, LMS, Rullst v12.3.0",
        "Rust, LMS, Rullst v13.1.0-rc.1",
    ),
    (
        "https://portfolio.rullst.win",
        "Rust, HTMX, Portfolio, Rullst v13.0.0-rc.2",
        "Rust, HTMX, Portfolio, Rullst v13.1.0-rc.1",
    ),
    (
        "https://saas.rullst.win",
        "Rust, SaaS, Rullst v13.0.0-rc.2",
        "Rust, SaaS, Rullst v13.1.0-rc.1",
    ),
];

#[async_trait]
impl Migration for UpdateShowcaseVersions {
    fn name(&self) -> &'static str {
        "m20261217000000_update_showcase_versions"
    }

    async fn up(&self) -> Result<(), rullst_orm::error::RullstError> {
        self.apply(rullst::db::Orm::pool()?).await
    }

    async fn down(&self) -> Result<(), rullst_orm::error::RullstError> {
        // Public content updates cannot restore later CMS edits safely.
        Ok(())
    }
}

impl UpdateShowcaseVersions {
    async fn apply(
        &self,
        pool: &rullst_orm::RullstPool,
    ) -> Result<(), rullst_orm::error::RullstError> {
        let mut tx = pool.begin().await?;
        // Boot invokes every migration again; apply this content revision once.
        rullst::db::sqlx::query(
            "CREATE TABLE IF NOT EXISTS portfolio_content_revisions (name TEXT PRIMARY KEY)",
        )
        .execute(&mut *tx)
        .await?;
        let applied: i64 = rullst::db::sqlx::query_scalar(
            "SELECT COUNT(*) FROM portfolio_content_revisions WHERE name = ?",
        )
        .bind(self.name())
        .fetch_one(&mut *tx)
        .await?;
        if applied != 0 {
            return Ok(());
        }
        // Only rows that still carry the seeded tags change, so CMS edits are kept.
        for (url, seeded, current) in VERSION_TAGS {
            rullst::db::sqlx::query(
                "UPDATE projects SET tags = ?, updated_at = datetime('now') WHERE url = ? AND tags = ?",
            )
            .bind(current)
            .bind(url)
            .bind(seeded)
            .execute(&mut *tx)
            .await?;
        }
        rullst::db::sqlx::query("INSERT INTO portfolio_content_revisions (name) VALUES (?)")
            .bind(self.name())
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rullst::db::sqlx;

    const SHOWCASE_URL: &str = "https://showcase.rullst.win";
    const SHOWCASE_TAGS: &str = "Rust, HTMX, Developer tools, Rullst v12.3.0";

    // The global ORM pool is initialized once per process by the refresh
    // migration's test, so this test uses its own pool with the seeded rows.
    async fn seeded_pool() -> rullst_orm::RullstPool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query("CREATE TABLE projects (id INTEGER PRIMARY KEY, url TEXT NOT NULL, tags TEXT NOT NULL, updated_at TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        let mut rows: Vec<(&str, &str)> = VERSION_TAGS
            .iter()
            .map(|(url, seeded, _)| (*url, *seeded))
            .collect();
        rows.push((SHOWCASE_URL, SHOWCASE_TAGS));
        for (url, tags) in rows {
            sqlx::query("INSERT INTO projects (url, tags) VALUES (?, ?)")
                .bind(url)
                .bind(tags)
                .execute(&pool)
                .await
                .unwrap();
        }
        pool
    }

    async fn tags_for(pool: &rullst_orm::RullstPool, url: &str) -> String {
        sqlx::query_scalar("SELECT tags FROM projects WHERE url = ?")
            .bind(url)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn updates_seeded_versions_once_and_keeps_edits_and_showcase() {
        let pool = seeded_pool().await;
        // A CMS edit made before this revision must survive it.
        sqlx::query("UPDATE projects SET tags = 'Edited in Nexus' WHERE url = ?")
            .bind("https://saas.rullst.win")
            .execute(&pool)
            .await
            .unwrap();

        UpdateShowcaseVersions.apply(&pool).await.unwrap();

        for (url, _, current) in VERSION_TAGS.iter().take(3) {
            assert_eq!(tags_for(&pool, url).await, *current);
        }
        assert_eq!(
            tags_for(&pool, "https://saas.rullst.win").await,
            "Edited in Nexus"
        );
        assert_eq!(tags_for(&pool, SHOWCASE_URL).await, SHOWCASE_TAGS);

        // A later boot does not overwrite edits made after the revision.
        sqlx::query("UPDATE projects SET tags = ? WHERE url = ?")
            .bind(VERSION_TAGS[1].1)
            .bind(VERSION_TAGS[1].0)
            .execute(&pool)
            .await
            .unwrap();
        UpdateShowcaseVersions.apply(&pool).await.unwrap();
        assert_eq!(tags_for(&pool, VERSION_TAGS[1].0).await, VERSION_TAGS[1].1);
    }

    #[test]
    fn seeded_tags_match_the_refresh_migration() {
        let refresh = include_str!("m20260919000000_refresh_showcase.rs");
        for (_, seeded, current) in VERSION_TAGS {
            assert!(refresh.contains(&format!("\"{seeded}\"")), "{seeded}");
            assert!(current.contains("Rullst v13.1.0-rc.1"));
        }
        assert!(refresh.contains(SHOWCASE_TAGS));
    }
}
