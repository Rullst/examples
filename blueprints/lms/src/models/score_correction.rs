use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "score_corrections")]
pub struct ScoreCorrection {
    pub id: i32,
    pub correction_key: String,
    pub actor_user_id: i32,
    pub subject_user_id: i32,
    pub course_id: i32,
    pub season_key: String,
    pub previous_score: i32,
    pub corrected_score: i32,
    pub reason: String,
    pub ruleset_version: String,
    pub occurred_at: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for ScoreCorrection {
    fn nexus_table() -> &'static str {
        "score_corrections"
    }
    fn nexus_label() -> &'static str {
        "Score Corrections"
    }
    fn nexus_icon() -> &'static str {
        "🛡️"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("correction_key", "Correction Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "actor_user_id",
                "Administrator",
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
            FieldMeta::new(
                "course_id",
                "Course",
                FieldKind::ForeignKey {
                    table: "courses",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new("season_key", "Season", FieldKind::Text).readonly(),
            FieldMeta::new("previous_score", "Previous Score", FieldKind::Number).readonly(),
            FieldMeta::new("corrected_score", "Corrected Score", FieldKind::Number).readonly(),
            FieldMeta::new("reason", "Reason", FieldKind::Textarea).readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("occurred_at", "Occurred At", FieldKind::DateTime).readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
