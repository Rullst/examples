use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "automation_rules")]
pub struct AutomationRule {
    pub id: i32,
    pub school_id: i32,
    pub name: String,
    pub trigger_kind: String,
    pub action_kind: String,
    pub config_json: String,
    pub enabled: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for AutomationRule {
    fn nexus_table() -> &'static str {
        "automation_rules"
    }
    fn nexus_label() -> &'static str {
        "Automation Rules"
    }
    fn nexus_icon() -> &'static str {
        "⚙️"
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
            FieldMeta::new("name", "Name", FieldKind::Text),
            FieldMeta::new("trigger_kind", "Trigger", FieldKind::Text),
            FieldMeta::new("action_kind", "Action", FieldKind::Text),
            FieldMeta::new("config_json", "Versioned Configuration", FieldKind::Json),
            FieldMeta::new("enabled", "Enabled", FieldKind::Boolean),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
