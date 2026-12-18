use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "activity_review_states")]
pub struct ActivityReviewState {
    pub id: i32,
    pub school_id: i32,
    pub subject_user_id: i32,
    pub course_id: i32,
    pub activity_id: i32,
    pub algorithm_version: String,
    pub repetitions: i32,
    pub lapses: i32,
    pub ease_milli: i32,
    pub interval_seconds: i64,
    pub due_at_epoch: i64,
    pub last_attempt_key: String,
    pub last_points: i32,
    pub last_max_score: i32,
    pub last_reviewed_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for ActivityReviewState {
    fn nexus_table() -> &'static str {
        "activity_review_states"
    }
    fn nexus_label() -> &'static str {
        "Activity Review States"
    }
    fn nexus_icon() -> &'static str {
        "🗓️"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "school_id",
                "School",
                FieldKind::ForeignKey {
                    table: "schools",
                    label_col: "name",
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
            FieldMeta::new("algorithm_version", "Algorithm", FieldKind::Text).readonly(),
            FieldMeta::new("repetitions", "Repetitions", FieldKind::Number).readonly(),
            FieldMeta::new("lapses", "Lapses", FieldKind::Number).readonly(),
            FieldMeta::new("ease_milli", "Ease (‰)", FieldKind::Number).readonly(),
            FieldMeta::new("interval_seconds", "Interval", FieldKind::Number).readonly(),
            FieldMeta::new("due_at_epoch", "Due Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("last_attempt_key", "Last Attempt", FieldKind::Text).readonly(),
            FieldMeta::new("last_points", "Last Points", FieldKind::Number).readonly(),
            FieldMeta::new("last_max_score", "Last Maximum", FieldKind::Number).readonly(),
            FieldMeta::new("last_reviewed_at_epoch", "Last Reviewed", FieldKind::Number).readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
