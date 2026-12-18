use rullst::db::async_trait;
use rullst::db::schema::Migration;
use rullst::db::{Orm, sqlx};

pub struct MigrationImpl;

/// One `ALTER TABLE` per `timestamps()` column, written out so every statement
/// is a static string.
macro_rules! to_text {
    ($table:literal, $column:literal) => {
        (
            $table,
            $column,
            concat!(
                "ALTER TABLE ",
                $table,
                " ALTER COLUMN ",
                $column,
                " DROP DEFAULT, ALTER COLUMN ",
                $column,
                " TYPE TEXT USING ",
                $column,
                "::text, ALTER COLUMN ",
                $column,
                " SET DEFAULT CURRENT_TIMESTAMP"
            ),
        )
    };
}

/// The `created_at`/`updated_at` columns that `Schema::timestamps()` creates.
/// Rullst 12 made them `TEXT DEFAULT CURRENT_TIMESTAMP`, which is what the
/// staging and production databases still have and what the models' `String`
/// fields read. Since Rullst 13.0.0-alpha.3 the same migrations create
/// `TIMESTAMPTZ` on a fresh database, where inserting a `String` fails.
const TIMESTAMP_COLUMNS: [(&str, &str, &str); 12] = [
    to_text!("users", "created_at"),
    to_text!("users", "updated_at"),
    to_text!("purchase_attempts", "created_at"),
    to_text!("purchase_attempts", "updated_at"),
    to_text!("provider_events", "created_at"),
    to_text!("provider_events", "updated_at"),
    to_text!("entitlements", "created_at"),
    to_text!("entitlements", "updated_at"),
    to_text!("tester_certificates", "created_at"),
    to_text!("tester_certificates", "updated_at"),
    to_text!("refund_requests", "created_at"),
    to_text!("refund_requests", "updated_at"),
];

#[async_trait]
impl Migration for MigrationImpl {
    fn name(&self) -> &'static str {
        "m20261217000008_keep_text_timestamps"
    }

    /// Converts only `TIMESTAMPTZ` columns, so a database created by Rullst 12
    /// (staging and production) is left unchanged.
    async fn up(&self) -> Result<(), rullst_orm::error::RullstError> {
        let pool = Orm::pool()?;
        let mut tx = pool.begin().await?;
        for (table, column, alter) in TIMESTAMP_COLUMNS {
            let data_type: Option<String> = sqlx::query_scalar(
                "SELECT data_type::text FROM information_schema.columns \
                 WHERE table_schema = current_schema() AND table_name = $1 AND column_name = $2",
            )
            .bind(table)
            .bind(column)
            .fetch_optional(&mut *tx)
            .await?;
            if data_type.as_deref() == Some("timestamp with time zone") {
                sqlx::query(alter).execute(&mut *tx).await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }

    async fn down(&self) -> Result<(), rullst_orm::error::RullstError> {
        // Forward-only: converting the columns back would change deployed data types.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::user::User;

    #[test]
    fn statements_name_their_own_table_and_column() {
        for (table, column, alter) in TIMESTAMP_COLUMNS {
            assert!(alter.starts_with(&format!("ALTER TABLE {table} ALTER COLUMN {column} ")));
            assert!(alter.contains(&format!("TYPE TEXT USING {column}::text")));
        }
    }

    /// Needs an empty, throwaway PostgreSQL database in `SAAS_TEST_DATABASE_URL`.
    /// CI sets it together with `SAAS_REQUIRE_DATABASE_TESTS=true`.
    #[tokio::test]
    async fn fresh_database_accepts_registration_with_deployed_column_types() {
        let url = std::env::var("SAAS_TEST_DATABASE_URL").unwrap_or_default();
        if url.trim().is_empty() {
            assert!(
                std::env::var("SAAS_REQUIRE_DATABASE_TESTS").as_deref() != Ok("true"),
                "SAAS_TEST_DATABASE_URL is required when SAAS_REQUIRE_DATABASE_TESTS=true"
            );
            eprintln!("skipped: SAAS_TEST_DATABASE_URL is not set");
            return;
        }
        Orm::init(&url).await.unwrap();
        let pool = Orm::pool().unwrap();
        let existing: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = current_schema() AND table_name = 'users'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        assert_eq!(
            existing, 0,
            "SAAS_TEST_DATABASE_URL must be an empty database"
        );

        for migration in crate::migrations::get_migrations() {
            migration.up().await.unwrap();
        }
        for (table, column, _) in TIMESTAMP_COLUMNS {
            let (data_type, default): (String, Option<String>) = sqlx::query_as(
                "SELECT data_type::text, column_default::text FROM information_schema.columns \
                 WHERE table_schema = current_schema() AND table_name = $1 AND column_name = $2",
            )
            .bind(table)
            .bind(column)
            .fetch_one(pool)
            .await
            .unwrap();
            assert_eq!(data_type, "text", "{table}.{column}");
            assert!(
                default.is_some_and(|value| value.to_uppercase().contains("CURRENT_TIMESTAMP")),
                "{table}.{column}"
            );
        }

        // Registration inserts the model with empty timestamp strings.
        let mut user = User {
            id: 0,
            name: "Fresh Database".into(),
            email: "fresh-database@example.com".into(),
            password_hash: Some("not-a-real-hash".into()),
            oauth_provider: None,
            oauth_id: None,
            created_at: String::new(),
            updated_at: String::new(),
            snapshot: rullst::db::RowSnapshot::default(),
        };
        let mut transaction = Orm::begin_transaction().await.unwrap();
        user.save_with_tx(&mut transaction).await.unwrap();
        transaction.commit().await.unwrap();
        let found = User::find_by_email("fresh-database@example.com")
            .await
            .unwrap()
            .expect("registered user");
        assert_eq!(found.name, "Fresh Database");

        // A row written by SQL takes the column default and still reads as `String`.
        sqlx::query(
            "INSERT INTO users (name, email) VALUES ('Default Timestamps', 'defaults@example.com')",
        )
        .execute(pool)
        .await
        .unwrap();
        let defaulted = User::find_by_email("defaults@example.com")
            .await
            .unwrap()
            .expect("inserted user");
        assert!(!defaulted.created_at.is_empty());

        // On text columns, as in staging and production, the migration changes nothing.
        MigrationImpl.up().await.unwrap();
        let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(after, 2);
    }
}
