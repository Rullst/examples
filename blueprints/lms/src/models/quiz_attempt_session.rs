use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "quiz_attempt_sessions")]
pub struct QuizAttemptSession {
    pub id: i32,
    pub attempt_key: String,
    pub quiz_id: i32,
    pub actor_user_id: i32,
    pub subject_user_id: i32,
    pub ruleset_version: String,
    pub status: String,
    pub started_at_epoch: i64,
    pub expires_at_epoch: i64,
    pub presentation_json: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for QuizAttemptSession {
    fn nexus_table() -> &'static str {
        "quiz_attempt_sessions"
    }
    fn nexus_label() -> &'static str {
        "Quiz Attempt Sessions"
    }
    fn nexus_icon() -> &'static str {
        "⏱️"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("attempt_key", "Attempt Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "quiz_id",
                "Quiz",
                FieldKind::ForeignKey {
                    table: "quizzes",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new(
                "actor_user_id",
                "Actor",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new(
                "subject_user_id",
                "Learner",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("status", "Status", FieldKind::Text).readonly(),
            FieldMeta::new("started_at_epoch", "Started Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("expires_at_epoch", "Expires Epoch", FieldKind::Number).readonly(),
            FieldMeta::new(
                "presentation_json",
                "Persisted Presentation",
                FieldKind::Json,
            )
            .readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
