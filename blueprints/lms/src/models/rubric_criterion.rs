use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "rubric_criteria")]
pub struct RubricCriterion {
    pub id: i32,
    pub assignment_id: i32,
    pub criterion_key: String,
    pub label: String,
    pub max_points: i32,
    pub position: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for RubricCriterion {
    fn nexus_table() -> &'static str {
        "rubric_criteria"
    }
    fn nexus_label() -> &'static str {
        "Rubric Criteria"
    }
    fn nexus_icon() -> &'static str {
        "📏"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "assignment_id",
                "Assignment",
                FieldKind::ForeignKey {
                    table: "assignments",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new("criterion_key", "Criterion Key", FieldKind::Text).readonly(),
            FieldMeta::new("label", "Label", FieldKind::Text).readonly(),
            FieldMeta::new("max_points", "Max Points", FieldKind::Number).readonly(),
            FieldMeta::new("position", "Position", FieldKind::Number).readonly(),
        ]
    }
}
