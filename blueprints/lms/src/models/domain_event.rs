use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "academy_outbox")]
pub struct DomainEvent {
    pub id: i32,
    pub school_id: i32,
    pub event_key: String,
    pub event_kind: String,
    pub subject_user_id: i32,
    pub payload_json: String,
    pub status: String,
    pub attempts: i32,
    pub claimed_by: String,
    pub claim_key: String,
    pub last_error: String,
    pub available_at: String,
    pub available_at_epoch: i64,
    pub claim_expires_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for DomainEvent {
    fn nexus_table() -> &'static str {
        "academy_outbox"
    }
    fn nexus_label() -> &'static str {
        "Domain Event Outbox"
    }
    fn nexus_icon() -> &'static str {
        "📨"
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
            FieldMeta::new("event_key", "Event Key", FieldKind::Text).readonly(),
            FieldMeta::new("event_kind", "Event Kind", FieldKind::Text).readonly(),
            FieldMeta::new(
                "subject_user_id",
                "Learner",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("payload_json", "Versioned Payload", FieldKind::Json).readonly(),
            FieldMeta::new("status", "Delivery Status", FieldKind::Text).readonly(),
            FieldMeta::new("attempts", "Delivery Attempts", FieldKind::Number).readonly(),
            FieldMeta::new("claimed_by", "Claimed By", FieldKind::Text).readonly(),
            FieldMeta::new("claim_key", "Claim Key", FieldKind::Text)
                .hidden()
                .readonly(),
            FieldMeta::new("last_error", "Last Error", FieldKind::Text).readonly(),
            FieldMeta::new("available_at", "Available At", FieldKind::DateTime).readonly(),
            FieldMeta::new("available_at_epoch", "Available Epoch", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "claim_expires_at_epoch",
                "Claim Expires Epoch",
                FieldKind::Number,
            )
            .readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
