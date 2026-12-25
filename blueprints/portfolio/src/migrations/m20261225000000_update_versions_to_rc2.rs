use rullst::db::{async_trait, schema::Migration};

/// Moves the version text of the five Rullst projects of the public portfolio
/// from v13.1.0-rc.1 to v13.1.0-rc.2, the release each application now runs.
pub struct UpdateVersionsToRc2;

const UPDATE_TAGS: &str =
    "UPDATE projects SET tags = ?, updated_at = datetime('now') WHERE url = ? AND tags = ?";
const UPDATE_DESCRIPTION: &str = "UPDATE projects SET description = ?, updated_at = datetime('now') WHERE url = ? AND description = ?";

/// The statement, the project URL, the text written by the earlier revisions
/// (`m20261217000000_update_showcase_versions` and
/// `m20261218000000_update_framework_showcase_version`) and the new text. A
/// column changes only while it still holds the earlier text.
const VERSION_TEXTS: [(&str, &str, &str, &str); 6] = [
    (
        UPDATE_TAGS,
        "https://rullst.win/",
        "Rust, Rullst v13.1.0-rc.1, Web framework",
        "Rust, Rullst v13.1.0-rc.2, Web framework",
    ),
    (
        UPDATE_TAGS,
        "https://lms.rullst.win",
        "Rust, LMS, Rullst v13.1.0-rc.1",
        "Rust, LMS, Rullst v13.1.0-rc.2",
    ),
    (
        UPDATE_TAGS,
        "https://portfolio.rullst.win",
        "Rust, HTMX, Portfolio, Rullst v13.1.0-rc.1",
        "Rust, HTMX, Portfolio, Rullst v13.1.0-rc.2",
    ),
    (
        UPDATE_TAGS,
        "https://saas.rullst.win",
        "Rust, SaaS, Rullst v13.1.0-rc.1",
        "Rust, SaaS, Rullst v13.1.0-rc.2",
    ),
    (
        UPDATE_TAGS,
        "https://showcase.rullst.win",
        "Rust, HTMX, Developer tools, Rullst v13.1.0-rc.1",
        "Rust, HTMX, Developer tools, Rullst v13.1.0-rc.2",
    ),
    (
        UPDATE_DESCRIPTION,
        "https://showcase.rullst.win",
        "Explore interactive framework demos, developer tools, and integrations built with Rullst v13.1.0-rc.1.",
        "Explore interactive framework demos, developer tools, and integrations built with Rullst v13.1.0-rc.2.",
    ),
];

#[async_trait]
impl Migration for UpdateVersionsToRc2 {
    fn name(&self) -> &'static str {
        "m20261225000000_update_versions_to_rc2"
    }

    async fn up(&self) -> Result<(), rullst_orm::error::RullstError> {
        self.apply(rullst::db::Orm::pool()?).await
    }

    async fn down(&self) -> Result<(), rullst_orm::error::RullstError> {
        // Public content updates cannot restore later CMS edits safely.
        Ok(())
    }
}

impl UpdateVersionsToRc2 {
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
        // Earlier values only, so CMS edits are kept.
        for (statement, url, earlier, current) in VERSION_TEXTS {
            rullst::db::sqlx::query(statement)
                .bind(current)
                .bind(url)
                .bind(earlier)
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
    // migration's test, so this test uses its own pool with the earlier rows.
    async fn pool_with_rc1_rows() -> rullst_orm::RullstPool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query("CREATE TABLE projects (id INTEGER PRIMARY KEY, url TEXT NOT NULL, description TEXT NOT NULL, tags TEXT NOT NULL, updated_at TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        for (statement, url, earlier, _) in VERSION_TEXTS {
            if statement == UPDATE_TAGS {
                sqlx::query("INSERT INTO projects (url, description, tags) VALUES (?, ?, ?)")
                    .bind(url)
                    .bind(VERSION_TEXTS[5].2)
                    .bind(earlier)
                    .execute(&pool)
                    .await
                    .unwrap();
            }
        }
        pool
    }

    async fn row(pool: &rullst_orm::RullstPool, url: &str) -> (String, String) {
        sqlx::query_as("SELECT description, tags FROM projects WHERE url = ?")
            .bind(url)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn updates_each_project_once_and_keeps_cms_edits() {
        let pool = pool_with_rc1_rows().await;
        // A CMS edit made before this revision must survive it.
        sqlx::query("UPDATE projects SET tags = 'Edited in Nexus' WHERE url = ?")
            .bind("https://saas.rullst.win")
            .execute(&pool)
            .await
            .unwrap();

        UpdateVersionsToRc2.apply(&pool).await.unwrap();

        for (statement, url, _, current) in VERSION_TEXTS {
            let (description, tags) = row(&pool, url).await;
            if url == "https://saas.rullst.win" {
                assert_eq!(tags, "Edited in Nexus");
            } else if statement == UPDATE_TAGS {
                assert_eq!(tags, current);
            } else {
                assert_eq!(description, current);
            }
        }
        // Another project with the same description but a different URL is untouched.
        assert_eq!(
            row(&pool, "https://rullst.win/").await.0,
            VERSION_TEXTS[5].2
        );

        // A later boot does not overwrite edits made after the revision.
        let (_, url, earlier, _) = VERSION_TEXTS[1];
        sqlx::query("UPDATE projects SET tags = ? WHERE url = ?")
            .bind(earlier)
            .bind(url)
            .execute(&pool)
            .await
            .unwrap();
        UpdateVersionsToRc2.apply(&pool).await.unwrap();
        assert_eq!(row(&pool, url).await.1, earlier);
    }

    #[test]
    fn earlier_texts_match_the_revisions_that_wrote_them() {
        let versions = include_str!("m20261217000000_update_showcase_versions.rs");
        let framework = include_str!("m20261218000000_update_framework_showcase_version.rs");
        for (_, _, earlier, current) in VERSION_TEXTS {
            let quoted = format!("\"{earlier}\"");
            assert!(
                versions.contains(&quoted) || framework.contains(&quoted),
                "{earlier}"
            );
            assert_eq!(current, earlier.replace("rc.1", "rc.2"));
        }
    }
}
