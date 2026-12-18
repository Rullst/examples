use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "activities")]
pub struct Activity {
    pub id: i32,
    pub lesson_id: i32,
    pub title: String,
    pub activity_kind: String,
    pub max_score: i32,
    pub ruleset_version: String,
    pub season_key: String,
    pub evidence_sha256: String,
    pub config_json: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for Activity {
    fn nexus_table() -> &'static str {
        "activities"
    }
    fn nexus_label() -> &'static str {
        "Activities"
    }
    fn nexus_icon() -> &'static str {
        "🎯"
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
            FieldMeta::new("title", "Title", FieldKind::Text),
            FieldMeta::new(
                "activity_kind",
                "Kind",
                FieldKind::Enum {
                    options: vec!["quiz", "exercise", "project", "game"],
                },
            ),
            FieldMeta::new("max_score", "Maximum Score", FieldKind::Number),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text),
            FieldMeta::new("season_key", "Season", FieldKind::Text),
            FieldMeta::new("evidence_sha256", "Evidence SHA-256", FieldKind::Text),
            FieldMeta::new("config_json", "Versioned Configuration", FieldKind::Json),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
