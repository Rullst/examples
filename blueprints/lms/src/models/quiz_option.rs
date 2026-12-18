use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "quiz_options")]
pub struct QuizOption {
    pub id: i32,
    pub question_id: i32,
    pub label: String,
    pub position: i32,
    pub is_correct: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for QuizOption {
    fn nexus_table() -> &'static str {
        "quiz_options"
    }
    fn nexus_label() -> &'static str {
        "Quiz Options"
    }
    fn nexus_icon() -> &'static str {
        "☑️"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "question_id",
                "Question",
                FieldKind::ForeignKey {
                    table: "quiz_questions",
                    label_col: "prompt",
                },
            ),
            FieldMeta::new("label", "Label", FieldKind::Text),
            FieldMeta::new("position", "Position", FieldKind::Number),
            FieldMeta::new("is_correct", "Correct", FieldKind::Boolean),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
