use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "role_assignments")]
pub struct RoleAssignment {
    pub id: i32,
    pub assignment_key: String,
    pub school_id: i32,
    pub user_id: i32,
    pub role: String,
    pub granted_by: i32,
    pub valid_from_epoch: i64,
    pub expires_at_epoch: i64,
    pub status: String,
    pub reason: String,
    pub revocation_key: Option<String>,
    pub revoked_by: Option<i32>,
    pub revoked_at_epoch: Option<i64>,
    pub revocation_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for RoleAssignment {
    fn nexus_table() -> &'static str {
        "role_assignments"
    }
    fn nexus_label() -> &'static str {
        "Education Role Assignments"
    }
    fn nexus_icon() -> &'static str {
        "🪪"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("assignment_key", "Assignment Key", FieldKind::Text).readonly(),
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
                "Subject",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("role", "Role", FieldKind::Text).readonly(),
            FieldMeta::new(
                "granted_by",
                "Granted By",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("valid_from_epoch", "Valid From", FieldKind::Number).readonly(),
            FieldMeta::new("expires_at_epoch", "Expires At", FieldKind::Number).readonly(),
            FieldMeta::new("status", "Status", FieldKind::Text).readonly(),
            FieldMeta::new("reason", "Reason", FieldKind::Textarea).readonly(),
            FieldMeta::new("revocation_key", "Revocation Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "revoked_by",
                "Revoked By",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("revoked_at_epoch", "Revoked At", FieldKind::Number).readonly(),
            FieldMeta::new(
                "revocation_reason",
                "Revocation Reason",
                FieldKind::Textarea,
            )
            .readonly(),
        ]
    }
}
