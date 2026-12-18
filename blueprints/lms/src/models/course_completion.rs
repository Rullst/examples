use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "course_completions")]
pub struct CourseCompletion {
    pub id: i32,
    pub completion_key: String,
    pub subject_user_id: i32,
    pub course_id: i32,
    pub course_version_id: i32,
    pub ruleset_version: String,
    pub completed_at_epoch: i64,
    pub evidence_json: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for CourseCompletion {
    fn nexus_table() -> &'static str {
        "course_completions"
    }
    fn nexus_label() -> &'static str {
        "Course Completions"
    }
    fn nexus_icon() -> &'static str {
        "🏁"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("completion_key", "Completion Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "subject_user_id",
                "Learner",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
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
            FieldMeta::new(
                "course_version_id",
                "Course Version",
                FieldKind::ForeignKey {
                    table: "course_versions",
                    label_col: "version_key",
                },
            )
            .readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("completed_at_epoch", "Completed Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("evidence_json", "Evidence", FieldKind::Json).readonly(),
        ]
    }
}
