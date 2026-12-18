use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "assignment_grades")]
pub struct AssignmentGrade {
    pub id: i32,
    pub grading_key: String,
    pub assignment_id: i32,
    pub submission_id: i32,
    pub grader_user_id: i32,
    pub subject_user_id: i32,
    pub points_awarded: i32,
    pub max_points: i32,
    pub feedback: String,
    pub ruleset_version: String,
    pub request_json: String,
    pub graded_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for AssignmentGrade {
    fn nexus_table() -> &'static str {
        "assignment_grades"
    }
    fn nexus_label() -> &'static str {
        "Assignment Grades"
    }
    fn nexus_icon() -> &'static str {
        "✅"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("grading_key", "Grading Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "assignment_id",
                "Assignment",
                FieldKind::ForeignKey {
                    table: "assignments",
                    label_col: "title",
                },
            )
            .readonly(),
            FieldMeta::new(
                "submission_id",
                "Submission",
                FieldKind::ForeignKey {
                    table: "assignment_submissions",
                    label_col: "submission_key",
                },
            )
            .readonly(),
            FieldMeta::new(
                "grader_user_id",
                "Evaluator",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new(
                "subject_user_id",
                "Learner",
                FieldKind::ForeignKey {
                    table: "users",
                    label_col: "email",
                },
            )
            .readonly(),
            FieldMeta::new("points_awarded", "Points", FieldKind::Number).readonly(),
            FieldMeta::new("max_points", "Maximum", FieldKind::Number).readonly(),
            FieldMeta::new("feedback", "Feedback", FieldKind::Textarea).readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("request_json", "Canonical Request", FieldKind::Json)
                .hidden()
                .readonly(),
            FieldMeta::new("graded_at_epoch", "Graded Epoch", FieldKind::Number).readonly(),
        ]
    }
}
