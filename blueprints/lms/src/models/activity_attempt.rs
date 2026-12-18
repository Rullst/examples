use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "activity_attempts")]
pub struct ActivityAttempt {
    pub id: i32,
    pub attempt_key: String,
    pub activity_id: i32,
    pub actor_user_id: i32,
    pub subject_user_id: i32,
    pub activity_kind: String,
    pub ruleset_version: String,
    pub state_json: String,
    pub submission_key: String,
    pub points: i32,
    pub max_score: i32,
    pub started_at_epoch: i64,
    pub finished_at_epoch: i64,
    pub evidence_sha256: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for ActivityAttempt {
    fn nexus_table() -> &'static str {
        "activity_attempts"
    }
    fn nexus_label() -> &'static str {
        "Activity Attempts"
    }
    fn nexus_icon() -> &'static str {
        "🧩"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("attempt_key", "Attempt", FieldKind::Text).readonly(),
            FieldMeta::new(
                "activity_id",
                "Activity",
                FieldKind::ForeignKey {
                    table: "activities",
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
            FieldMeta::new("activity_kind", "Kind", FieldKind::Text).readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("state_json", "Bounded State", FieldKind::Json)
                .hidden()
                .readonly(),
            FieldMeta::new("submission_key", "Submission", FieldKind::Text).readonly(),
            FieldMeta::new("points", "Points", FieldKind::Number).readonly(),
            FieldMeta::new("max_score", "Maximum Score", FieldKind::Number).readonly(),
            FieldMeta::new("started_at_epoch", "Started Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("finished_at_epoch", "Finished Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("evidence_sha256", "Evidence SHA-256", FieldKind::Text).readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
