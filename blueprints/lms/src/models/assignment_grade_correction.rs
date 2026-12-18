use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "assignment_grade_corrections")]
pub struct AssignmentGradeCorrection {
    pub id: i32,
    pub correction_key: String,
    pub assignment_grade_id: i32,
    pub actor_user_id: i32,
    pub previous_points: i32,
    pub corrected_points: i32,
    pub max_points: i32,
    pub reason: String,
    pub scores_json: String,
    pub request_json: String,
    pub corrected_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for AssignmentGradeCorrection {
    fn nexus_table() -> &'static str {
        "assignment_grade_corrections"
    }
    fn nexus_label() -> &'static str {
        "Assignment Grade Corrections"
    }
    fn nexus_icon() -> &'static str {
        "🧾"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("correction_key", "Correction Key", FieldKind::Text).readonly(),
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
                "actor_user_id",
                "Administrator",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("previous_points", "Before", FieldKind::Number).readonly(),
            FieldMeta::new("corrected_points", "After", FieldKind::Number).readonly(),
            FieldMeta::new("max_points", "Maximum", FieldKind::Number).readonly(),
            FieldMeta::new("reason", "Reason", FieldKind::Textarea).readonly(),
            FieldMeta::new("scores_json", "Criterion Scores", FieldKind::Json).readonly(),
            FieldMeta::new("request_json", "Canonical Request", FieldKind::Json)
                .hidden()
                .readonly(),
            FieldMeta::new("corrected_at_epoch", "Corrected Epoch", FieldKind::Number).readonly(),
        ]
    }
}
