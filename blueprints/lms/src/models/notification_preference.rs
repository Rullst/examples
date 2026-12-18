use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "notification_preferences")]
pub struct NotificationPreference {
    pub id: i32,
    pub school_id: i32,
    pub user_id: i32,
    pub channel: String,
    pub enabled: i32,
    pub locale: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for NotificationPreference {
    fn nexus_table() -> &'static str {
        "notification_preferences"
    }
    fn nexus_label() -> &'static str {
        "Notification Preferences"
    }
    fn nexus_icon() -> &'static str {
        "⚙️"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "school_id",
                "School",
                FieldKind::ForeignKey {
                    table: "schools",
                    label_col: "name",
                },
            )
            .readonly(),
            FieldMeta::new(
                "user_id",
                "Learner",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("channel", "Channel", FieldKind::Text).readonly(),
            FieldMeta::new("enabled", "Enabled", FieldKind::Boolean).readonly(),
            FieldMeta::new("locale", "Locale", FieldKind::Text).readonly(),
        ]
    }
}
