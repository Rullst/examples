use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "notifications")]
pub struct Notification {
    pub id: i32,
    pub school_id: i32,
    pub notification_key: String,
    pub user_id: i32,
    pub channel: String,
    pub locale: String,
    pub localization_key: String,
    pub payload_json: String,
    pub status: String,
    pub source_event_key: String,
    pub read_at: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for Notification {
    fn nexus_table() -> &'static str {
        "notifications"
    }
    fn nexus_label() -> &'static str {
        "Notifications"
    }
    fn nexus_icon() -> &'static str {
        "🔔"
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
            FieldMeta::new("notification_key", "Notification Key", FieldKind::Text).readonly(),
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
            FieldMeta::new("locale", "Locale", FieldKind::Text).readonly(),
            FieldMeta::new("localization_key", "Localization Key", FieldKind::Text).readonly(),
            FieldMeta::new("payload_json", "Payload", FieldKind::Json).readonly(),
            FieldMeta::new("status", "Status", FieldKind::Text).readonly(),
            FieldMeta::new("source_event_key", "Source Event", FieldKind::Text).readonly(),
            FieldMeta::new("read_at", "Read At", FieldKind::Text).readonly(),
        ]
    }
}
