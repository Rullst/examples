use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "lesson_release_rules")]
pub struct LessonReleaseRule {
    pub id: i32,
    pub lesson_id: i32,
    pub ruleset_version: String,
    pub release_at_epoch: i64,
    pub expire_at_epoch: i64,
    pub prerequisite_lesson_id: i32,
    pub required_progress_percent: i32,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for LessonReleaseRule {
    fn nexus_table() -> &'static str {
        "lesson_release_rules"
    }
    fn nexus_label() -> &'static str {
        "Lesson Release Rules"
    }
    fn nexus_icon() -> &'static str {
        "🔐"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "lesson_id",
                "Lesson",
                FieldKind::ForeignKey {
                    table: "lessons",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("release_at_epoch", "Release Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("expire_at_epoch", "Expire Epoch", FieldKind::Number).readonly(),
            FieldMeta::new(
                "prerequisite_lesson_id",
                "Prerequisite",
                FieldKind::ForeignKey {
                    table: "lessons",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new(
                "required_progress_percent",
                "Required Progress %",
                FieldKind::Number,
            )
            .readonly(),
            FieldMeta::new("status", "Status", FieldKind::Text).readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
