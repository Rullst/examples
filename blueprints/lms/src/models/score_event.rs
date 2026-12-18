use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "score_events")]
pub struct ScoreEvent {
    pub id: i32,
    pub idempotency_key: String,
    pub schema_version: i32,
    pub origin: String,
    pub actor_user_id: i32,
    pub subject_user_id: i32,
    pub course_id: i32,
    pub activity_id: i32,
    pub attempt_key: String,
    pub points: i32,
    pub max_score: i32,
    pub occurred_at: String,
    pub ruleset_version: String,
    pub evidence_sha256: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for ScoreEvent {
    fn nexus_table() -> &'static str {
        "score_events"
    }
    fn nexus_label() -> &'static str {
        "Score Events"
    }
    fn nexus_icon() -> &'static str {
        "🧾"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("idempotency_key", "Idempotency Key", FieldKind::Text).readonly(),
            FieldMeta::new("schema_version", "Schema Version", FieldKind::Number).readonly(),
            FieldMeta::new("origin", "Origin", FieldKind::Text).readonly(),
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
                "activity_id",
                "Activity",
                FieldKind::ForeignKey {
                    table: "activities",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new("attempt_key", "Attempt", FieldKind::Text).readonly(),
            FieldMeta::new("points", "Points", FieldKind::Number).readonly(),
            FieldMeta::new("max_score", "Maximum Score", FieldKind::Number).readonly(),
            FieldMeta::new("occurred_at", "Occurred At", FieldKind::DateTime).readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("evidence_sha256", "Evidence SHA-256", FieldKind::Text).readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
