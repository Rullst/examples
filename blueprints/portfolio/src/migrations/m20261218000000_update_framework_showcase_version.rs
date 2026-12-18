use rullst::db::{async_trait, schema::Migration};

/// Moves the "Rullst Framework Showcase" project (row 4 of the public
/// portfolio) from Rullst v12.3.0 to v13.1.0-rc.1, now that the showcase
/// application runs that release.
pub struct UpdateFrameworkShowcaseVersion;

const SHOWCASE_URL: &str = "https://showcase.rullst.win";

/// Columns written by `m20260919000000_refresh_showcase`: the statement that
/// updates one, its seeded value and the value for the release the showcase
/// now runs. A column changes only while it still holds the seeded value.
const SHOWCASE_COLUMNS: [(&str, &str, &str); 2] = [
    (
        "UPDATE projects SET description = ?, updated_at = datetime('now') WHERE url = ? AND description = ?",
        "Explore interactive framework demos, developer tools, and integrations built with Rullst v12.3.0.",
        "Explore interactive framework demos, developer tools, and integrations built with Rullst v13.1.0-rc.1.",
    ),
    (
        "UPDATE projects SET tags = ?, updated_at = datetime('now') WHERE url = ? AND tags = ?",
        "Rust, HTMX, Developer tools, Rullst v12.3.0",
        "Rust, HTMX, Developer tools, Rullst v13.1.0-rc.1",
    ),
];

#[async_trait]
impl Migration for UpdateFrameworkShowcaseVersion {
    fn name(&self) -> &'static str {
        "m20261218000000_update_framework_showcase_version"
    }

    async fn up(&self) -> Result<(), rullst_orm::error::RullstError> {
        self.apply(rullst::db::Orm::pool()?).await
    }

    async fn down(&self) -> Result<(), rullst_orm::error::RullstError> {
        // Public content updates cannot restore later CMS edits safely.
        Ok(())
    }
}

impl UpdateFrameworkShowcaseVersion {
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
        // Seeded values only, so CMS edits are kept.
        for (statement, seeded, current) in SHOWCASE_COLUMNS {
            rullst::db::sqlx::query(statement)
                .bind(current)
                .bind(SHOWCASE_URL)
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

    // The global ORM pool is initialized once per process by the refresh
    // migration's test, so this test uses its own pool with the seeded rows.
    async fn seeded_pool() -> rullst_orm::RullstPool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query("CREATE TABLE projects (id INTEGER PRIMARY KEY, url TEXT NOT NULL, description TEXT NOT NULL, tags TEXT NOT NULL, updated_at TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        for (id, url) in [(3, "https://portfolio.rullst.win"), (4, SHOWCASE_URL)] {
            sqlx::query("INSERT INTO projects (id, url, description, tags) VALUES (?, ?, ?, ?)")
                .bind(id)
                .bind(url)
                .bind(SHOWCASE_COLUMNS[0].1)
                .bind(SHOWCASE_COLUMNS[1].1)
                .execute(&pool)
                .await
                .unwrap();
        }
        pool
    }

    async fn row(pool: &rullst_orm::RullstPool, id: i64) -> (String, String) {
        sqlx::query_as("SELECT description, tags FROM projects WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn updates_the_seeded_showcase_row_once() {
        let pool = seeded_pool().await;
        UpdateFrameworkShowcaseVersion.apply(&pool).await.unwrap();

        let current = (
            SHOWCASE_COLUMNS[0].2.to_string(),
            SHOWCASE_COLUMNS[1].2.to_string(),
        );
        assert_eq!(row(&pool, 4).await, current);
        // Another project with the same text but a different URL is untouched.
        assert_eq!(row(&pool, 3).await.1, SHOWCASE_COLUMNS[1].1);

        // A later boot does not overwrite edits made after the revision.
        sqlx::query("UPDATE projects SET tags = ? WHERE id = 4")
            .bind(SHOWCASE_COLUMNS[1].1)
            .execute(&pool)
            .await
            .unwrap();
        UpdateFrameworkShowcaseVersion.apply(&pool).await.unwrap();
        assert_eq!(row(&pool, 4).await.1, SHOWCASE_COLUMNS[1].1);
    }

    #[tokio::test]
    async fn keeps_a_column_edited_in_the_cms() {
        let pool = seeded_pool().await;
        sqlx::query("UPDATE projects SET description = 'Edited in Nexus' WHERE id = 4")
            .execute(&pool)
            .await
            .unwrap();
        UpdateFrameworkShowcaseVersion.apply(&pool).await.unwrap();
        assert_eq!(
            row(&pool, 4).await,
            (
                "Edited in Nexus".to_string(),
                SHOWCASE_COLUMNS[1].2.to_string()
            )
        );
    }

    #[test]
    fn seeded_values_match_the_refresh_migration() {
        let refresh = include_str!("m20260919000000_refresh_showcase.rs");
        assert!(refresh.contains(&format!("\"{SHOWCASE_URL}\"")));
        for (_, seeded, current) in SHOWCASE_COLUMNS {
            assert!(refresh.contains(&format!("\"{seeded}\"")), "{seeded}");
            assert!(current.contains("Rullst v13.1.0-rc.1"));
        }
    }
}
