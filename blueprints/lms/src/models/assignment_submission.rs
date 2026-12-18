use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "assignment_submissions")]
pub struct AssignmentSubmission {
    pub id: i32,
    pub submission_key: String,
    pub assignment_id: i32,
    pub actor_user_id: i32,
    pub subject_user_id: i32,
    pub attempt_number: i32,
    pub content_text: String,
    pub ruleset_version: String,
    pub status: String,
    pub submitted_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for AssignmentSubmission {
    fn nexus_table() -> &'static str {
        "assignment_submissions"
    }
    fn nexus_label() -> &'static str {
        "Assignment Submissions"
    }
    fn nexus_icon() -> &'static str {
        "📨"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("submission_key", "Submission Key", FieldKind::Text).readonly(),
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
                "actor_user_id",
                "Actor",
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
            FieldMeta::new("attempt_number", "Attempt", FieldKind::Number).readonly(),
            FieldMeta::new("content_text", "Submission", FieldKind::Textarea)
                .hidden()
                .readonly(),
            FieldMeta::new("ruleset_version", "Ruleset", FieldKind::Text).readonly(),
            FieldMeta::new("status", "Status", FieldKind::Text).readonly(),
            FieldMeta::new("submitted_at_epoch", "Submitted Epoch", FieldKind::Number).readonly(),
        ]
    }
}
