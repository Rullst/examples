use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "quizzes")]
pub struct Quiz {
    pub id: i32,
    pub lesson_id: i32,
    pub activity_id: i32,
    pub title: String,
    pub passing_score: i32,
    pub max_attempts: i32,
    pub time_limit_seconds: i32,
    pub ruleset_version: String,
    pub season_key: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for Quiz {
    fn nexus_table() -> &'static str {
        "quizzes"
    }
    fn nexus_label() -> &'static str {
        "Quizzes"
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
                "lesson_id",
                "Lesson",
                FieldKind::ForeignKey {
                    table: "lessons",
                    label_col: "title",
                },
            ),
            FieldMeta::new(
                "activity_id",
                "Score Activity",
                FieldKind::ForeignKey {
                    table: "activities",
                    label_col: "title",
                },
            ),
            FieldMeta::new("title", "Title", FieldKind::Text),
            FieldMeta::new("passing_score", "Passing Score", FieldKind::Number),
            FieldMeta::new("max_attempts", "Maximum Attempts", FieldKind::Number),
            FieldMeta::new(
                "time_limit_seconds",
                "Time Limit Seconds",
                FieldKind::Number,
            ),
            FieldMeta::new("ruleset_version", "Ruleset Version", FieldKind::Text),
            FieldMeta::new("season_key", "Leaderboard Season", FieldKind::Text),
            FieldMeta::new(
                "status",
                "Status",
                FieldKind::Enum {
                    options: vec!["draft", "published", "archived"],
                },
            ),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
