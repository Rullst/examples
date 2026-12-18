use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "user_achievements")]
pub struct UserAchievement {
    pub id: i32,
    pub school_id: i32,
    pub user_id: i32,
    pub achievement_id: i32,
    pub source_event_key: String,
    pub awarded_by_user_id: i32,
    pub awarded_at: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for UserAchievement {
    fn nexus_table() -> &'static str {
        "user_achievements"
    }
    fn nexus_label() -> &'static str {
        "Awarded Achievements"
    }
    fn nexus_icon() -> &'static str {
        "🎖️"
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
                "user_id",
                "Learner",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new(
                "achievement_id",
                "Achievement",
                FieldKind::ForeignKey {
                    table: "achievements",
                    label_col: "name",
                },
            )
            .readonly(),
            FieldMeta::new("source_event_key", "Source Event", FieldKind::Text).readonly(),
            FieldMeta::new(
                "awarded_by_user_id",
                "Recorded Actor",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("awarded_at", "Awarded At", FieldKind::DateTime).readonly(),
        ]
    }
}
