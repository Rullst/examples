use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "achievements")]
pub struct Achievement {
    pub id: i32,
    pub code: String,
    pub name: String,
    pub description: String,
    pub xp_reward: i32,
    pub enabled: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for Achievement {
    fn nexus_table() -> &'static str {
        "achievements"
    }
    fn nexus_label() -> &'static str {
        "Achievements"
    }
    fn nexus_icon() -> &'static str {
        "🏆"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("code", "Stable Code", FieldKind::Text),
            FieldMeta::new("name", "Name", FieldKind::Text),
            FieldMeta::new("description", "Description", FieldKind::Textarea),
            FieldMeta::new("xp_reward", "XP Reward", FieldKind::Number),
            FieldMeta::new("enabled", "Enabled", FieldKind::Boolean),
            FieldMeta::new("created_at", "Created At", FieldKind::Text).readonly(),
            FieldMeta::new("updated_at", "Updated At", FieldKind::Text).readonly(),
        ]
    }
}
