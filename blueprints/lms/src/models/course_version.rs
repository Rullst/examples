use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "course_versions")]
pub struct CourseVersion {
    pub id: i32,
    pub course_id: i32,
    pub version_key: String,
    pub revision: i32,
    pub status: String,
    pub content_json: String,
    pub authored_by: i32,
    pub reviewed_by: i32,
    pub scheduled_at_epoch: i64,
    pub published_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for CourseVersion {
    fn nexus_table() -> &'static str {
        "course_versions"
    }
    fn nexus_label() -> &'static str {
        "Course Versions"
    }
    fn nexus_icon() -> &'static str {
        "📚"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "course_id",
                "Course",
                FieldKind::ForeignKey {
                    table: "courses",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new("version_key", "Version Key", FieldKind::Text).readonly(),
            FieldMeta::new("revision", "Revision", FieldKind::Number).readonly(),
            FieldMeta::new("status", "State", FieldKind::Text).readonly(),
            FieldMeta::new("content_json", "Immutable Snapshot", FieldKind::Json).readonly(),
            FieldMeta::new(
                "authored_by",
                "Author",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new(
                "reviewed_by",
                "Reviewer",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("scheduled_at_epoch", "Scheduled Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("published_at_epoch", "Published Epoch", FieldKind::Number).readonly(),
        ]
    }
}
