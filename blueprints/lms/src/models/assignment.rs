use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "assignments")]
pub struct Assignment {
    pub id: i32,
    pub lesson_id: i32,
    pub title: String,
    pub instructions: String,
    pub ruleset_version: String,
    pub max_attempts: i32,
    pub due_at_epoch: i64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for Assignment {
    fn nexus_table() -> &'static str {
        "assignments"
    }
    fn nexus_label() -> &'static str {
        "Assignments"
    }
    fn nexus_icon() -> &'static str {
        "📝"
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
            FieldMeta::new("title", "Title", FieldKind::Text).readonly(),
            FieldMeta::new("instructions", "Instructions", FieldKind::Textarea).readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("max_attempts", "Max Attempts", FieldKind::Number).readonly(),
            FieldMeta::new("due_at_epoch", "Due Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("status", "Status", FieldKind::Text).readonly(),
        ]
    }
}
