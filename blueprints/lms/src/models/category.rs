use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};
#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "categories")]
pub struct Category {
    pub id: i32,
    pub name: String,
}
impl NexusModel for Category {
    fn nexus_table() -> &'static str {
        "categories"
    }
    fn nexus_label() -> &'static str {
        "Categories"
    }
    fn nexus_icon() -> &'static str {
        "📁"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("name", "Name", FieldKind::Text),
        ]
    }
}
