use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "course_publication_rollbacks")]
pub struct PublicationRollback {
    pub id: i32,
    pub rollback_key: String,
    pub course_id: i32,
    pub source_version_id: i32,
    pub replaced_version_id: i32,
    pub result_version_id: i32,
    pub actor_user_id: i32,
    pub reason: String,
    pub occurred_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for PublicationRollback {
    fn nexus_table() -> &'static str {
        "course_publication_rollbacks"
    }
    fn nexus_label() -> &'static str {
        "Publication Rollbacks"
    }
    fn nexus_icon() -> &'static str {
        "↩️"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("rollback_key", "Rollback Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "course_id",
                "Course",
                FieldKind::ForeignKey {
                    table: "courses",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new(
                "source_version_id",
                "Restored Source",
                FieldKind::ForeignKey {
                    table: "course_versions",
                    label_col: "version_key",
                },
            )
            .readonly(),
            FieldMeta::new(
                "replaced_version_id",
                "Replaced Version",
                FieldKind::ForeignKey {
                    table: "course_versions",
                    label_col: "version_key",
                },
            )
            .readonly(),
            FieldMeta::new(
                "result_version_id",
                "New Published Version",
                FieldKind::ForeignKey {
                    table: "course_versions",
                    label_col: "version_key",
                },
            )
            .readonly(),
            FieldMeta::new(
                "actor_user_id",
                "Administrator",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("reason", "Reason", FieldKind::Textarea).readonly(),
            FieldMeta::new("occurred_at_epoch", "Occurred Epoch", FieldKind::Number).readonly(),
        ]
    }
}
