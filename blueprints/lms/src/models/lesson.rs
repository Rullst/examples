use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};
#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "lessons")]
pub struct Lesson {
    pub id: i32,
    pub course_id: i32,
    pub module_id: i32,
    pub title: String,
    pub media_kind: String,
    pub media_url: String,
    pub captions_url: String,
    pub transcript: String,
    pub language_tag: String,
    pub duration: i32,
}
impl NexusModel for Lesson {
    fn nexus_table() -> &'static str {
        "lessons"
    }
    fn nexus_label() -> &'static str {
        "Lessons"
    }
    fn nexus_icon() -> &'static str {
        "▶️"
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
            FieldMeta::new(
                "module_id",
                "Module",
                FieldKind::ForeignKey {
                    table: "course_modules",
                    label_col: "title",
                },
            ),
            FieldMeta::new("title", "Title", FieldKind::Text),
            FieldMeta::new("media_kind", "Media Kind", FieldKind::Text),
            FieldMeta::new("media_url", "Media URL", FieldKind::Url),
            FieldMeta::new("captions_url", "Captions URL", FieldKind::Url),
            FieldMeta::new("transcript", "Transcript", FieldKind::Textarea),
            FieldMeta::new("language_tag", "Language", FieldKind::Text),
            FieldMeta::new("duration", "Duration (mins)", FieldKind::Number),
        ]
    }
}
