use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "activity_review_policies")]
pub struct ActivityReviewPolicy {
    pub id: i32,
    pub activity_id: i32,
    pub algorithm_version: String,
    pub passing_ratio_milli: i32,
    pub first_interval_seconds: i64,
    pub lapse_interval_seconds: i64,
    pub maximum_interval_seconds: i64,
    pub enabled: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for ActivityReviewPolicy {
    fn nexus_table() -> &'static str {
        "activity_review_policies"
    }
    fn nexus_label() -> &'static str {
        "Activity Review Policies"
    }
    fn nexus_icon() -> &'static str {
        "🧠"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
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
            FieldMeta::new(
                "passing_ratio_milli",
                "Passing Ratio (‰)",
                FieldKind::Number,
            ),
            FieldMeta::new(
                "first_interval_seconds",
                "First Interval",
                FieldKind::Number,
            ),
            FieldMeta::new(
                "lapse_interval_seconds",
                "Lapse Interval",
                FieldKind::Number,
            ),
            FieldMeta::new(
                "maximum_interval_seconds",
                "Maximum Interval",
                FieldKind::Number,
            ),
            FieldMeta::new("enabled", "Enabled", FieldKind::Boolean),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
