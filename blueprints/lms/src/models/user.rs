use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "users")]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    #[orm(hidden)]
    pub password_hash: Option<String>,
    pub oauth_provider: Option<String>,
    pub oauth_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl User {
    pub async fn find_by_email(email: &str) -> Result<Option<Self>, rullst_orm::Error> {
        Self::query()
            .where_eq("email", email.to_owned())
            .first()
            .await
    }
}

impl NexusModel for User {
    fn nexus_table() -> &'static str {
        "users"
    }
    fn nexus_label() -> &'static str {
        "Learners"
    }
    fn nexus_icon() -> &'static str {
        "👥"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("name", "Name", FieldKind::Text),
            FieldMeta::new("email", "Email", FieldKind::Text),
            FieldMeta::new("password_hash", "Password Hash", FieldKind::Text)
                .hidden()
                .readonly(),
            FieldMeta::new("oauth_provider", "OAuth Provider", FieldKind::Text).readonly(),
            FieldMeta::new("oauth_id", "OAuth ID", FieldKind::Text)
                .hidden()
                .readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
