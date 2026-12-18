use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "automation_executions")]
pub struct AutomationExecution {
    pub id: i32,
    pub school_id: i32,
    pub execution_key: String,
    pub rule_id: i32,
    pub source_event_key: String,
    pub actor_user_id: i32,
    pub subject_user_id: i32,
    pub action_kind: String,
    pub outcome: String,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for AutomationExecution {
    fn nexus_table() -> &'static str {
        "automation_executions"
    }
    fn nexus_label() -> &'static str {
        "Automation Executions"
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
                "school_id",
                "School",
                FieldKind::ForeignKey {
                    table: "schools",
                    label_col: "name",
                },
            )
            .readonly(),
            FieldMeta::new("execution_key", "Execution Key", FieldKind::Text).readonly(),
            FieldMeta::new(
                "rule_id",
                "Rule",
                FieldKind::ForeignKey {
                    table: "automation_rules",
                    label_col: "name",
                },
            )
            .readonly(),
            FieldMeta::new("source_event_key", "Source Event", FieldKind::Text).readonly(),
            FieldMeta::new(
                "actor_user_id",
                "Recorded Actor",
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
            FieldMeta::new("action_kind", "Action", FieldKind::Text).readonly(),
            FieldMeta::new("outcome", "Outcome", FieldKind::Text).readonly(),
        ]
    }
}
