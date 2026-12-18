use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "certificates")]
pub struct Certificate {
    pub id: i32,
    pub certificate_key: String,
    pub completion_id: i32,
    pub status: String,
    pub issued_at_epoch: i64,
    pub revocation_key: Option<String>,
    pub revoked_by: i32,
    pub revoked_at_epoch: i64,
    pub revocation_reason: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for Certificate {
    fn nexus_table() -> &'static str {
        "certificates"
    }
    fn nexus_label() -> &'static str {
        "Certificates"
    }
    fn nexus_icon() -> &'static str {
        "📜"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("certificate_key", "Public Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "completion_id",
                "Completion",
                FieldKind::ForeignKey {
                    table: "course_completions",
                    label_col: "completion_key",
                },
            )
            .readonly(),
            FieldMeta::new("status", "Status", FieldKind::Text).readonly(),
            FieldMeta::new("issued_at_epoch", "Issued Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("revocation_key", "Revocation Key", FieldKind::Text)
                .hidden()
                .readonly(),
            FieldMeta::new("revoked_by", "Revoked By", FieldKind::Number).readonly(),
            FieldMeta::new("revoked_at_epoch", "Revoked Epoch", FieldKind::Number).readonly(),
            FieldMeta::new(
                "revocation_reason",
                "Revocation Reason",
                FieldKind::Textarea,
            )
            .readonly(),
        ]
    }
}
