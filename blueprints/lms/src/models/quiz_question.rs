use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "quiz_questions")]
pub struct QuizQuestion {
    pub id: i32,
    pub quiz_id: i32,
    pub prompt: String,
    pub position: i32,
    pub points: i32,
    pub enabled: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for QuizQuestion {
    fn nexus_table() -> &'static str {
        "quiz_questions"
    }
    fn nexus_label() -> &'static str {
        "Quiz Questions"
    }
    fn nexus_icon() -> &'static str {
        "❓"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "quiz_id",
                "Quiz",
                FieldKind::ForeignKey {
                    table: "quizzes",
                    label_col: "title",
                },
            ),
            FieldMeta::new("prompt", "Prompt", FieldKind::Textarea),
            FieldMeta::new("position", "Position", FieldKind::Number),
            FieldMeta::new("points", "Points", FieldKind::Number),
            FieldMeta::new("enabled", "Enabled", FieldKind::Boolean),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
