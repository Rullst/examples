use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "rubric_scores")]
pub struct RubricScore {
    pub id: i32,
    pub assignment_grade_id: i32,
    pub criterion_id: i32,
    pub points_awarded: i32,
    pub feedback: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for RubricScore {
    fn nexus_table() -> &'static str {
        "rubric_scores"
    }
    fn nexus_label() -> &'static str {
        "Rubric Scores"
    }
    fn nexus_icon() -> &'static str {
        "📊"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new(
                "assignment_grade_id",
                "Grade",
                FieldKind::ForeignKey {
                    table: "assignment_grades",
                    label_col: "grading_key",
                },
            )
            .readonly(),
            FieldMeta::new(
                "criterion_id",
                "Criterion",
                FieldKind::ForeignKey {
                    table: "rubric_criteria",
                    label_col: "label",
                },
            )
            .readonly(),
            FieldMeta::new("points_awarded", "Points", FieldKind::Number).readonly(),
            FieldMeta::new("feedback", "Feedback", FieldKind::Textarea).readonly(),
        ]
    }
}
