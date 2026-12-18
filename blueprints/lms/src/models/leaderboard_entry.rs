use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm, serde::Serialize, serde::Deserialize)]
#[orm(full_row_save)]
#[orm(table = "leaderboard_entries")]
pub struct LeaderboardEntry {
    pub id: i32,
    pub user_id: i32,
    pub course_id: i32,
    pub season_key: String,
    pub score: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for LeaderboardEntry {
    fn nexus_table() -> &'static str {
        "leaderboard_entries"
    }
    fn nexus_label() -> &'static str {
        "Leaderboard"
    }
    fn nexus_icon() -> &'static str {
        "🥇"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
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
                "course_id",
                "Course",
                FieldKind::ForeignKey {
                    table: "courses",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new("season_key", "Season", FieldKind::Text).readonly(),
            FieldMeta::new("score", "Authoritative Score", FieldKind::Number).readonly(),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
