use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "course_modules")]
pub struct CourseModule {
    pub id: i32,
    pub course_id: i32,
    pub title: String,
    pub position: i32,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for CourseModule {
    fn nexus_table() -> &'static str {
        "course_modules"
    }
    fn nexus_label() -> &'static str {
        "Course Modules"
    }
    fn nexus_icon() -> &'static str {
        "🧭"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "course_id",
                "Course",
                FieldKind::ForeignKey {
                    table: "courses",
                    label_col: "title",
                },
            ),
            FieldMeta::new("title", "Title", FieldKind::Text),
            FieldMeta::new("position", "Position", FieldKind::Number),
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
