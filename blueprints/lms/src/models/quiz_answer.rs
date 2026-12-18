use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "quiz_answers")]
pub struct QuizAnswer {
    pub id: i32,
    pub attempt_id: i32,
    pub question_id: i32,
    pub option_id: i32,
    pub correct: i32,
    pub points_awarded: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for QuizAnswer {
    fn nexus_table() -> &'static str {
        "quiz_answers"
    }
    fn nexus_label() -> &'static str {
        "Quiz Answers"
    }
    fn nexus_icon() -> &'static str {
        "🔎"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "attempt_id",
                "Attempt",
                FieldKind::ForeignKey {
                    table: "quiz_attempts",
                    label_col: "attempt_key",
                },
            )
            .readonly(),
            FieldMeta::new(
                "question_id",
                "Question",
                FieldKind::ForeignKey {
                    table: "quiz_questions",
                    label_col: "prompt",
                },
            )
            .readonly(),
            FieldMeta::new(
                "option_id",
                "Selected Option",
                FieldKind::ForeignKey {
                    table: "quiz_options",
                    label_col: "label",
                },
            )
            .readonly(),
            FieldMeta::new("correct", "Correct", FieldKind::Boolean).readonly(),
            FieldMeta::new("points_awarded", "Points", FieldKind::Number).readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
