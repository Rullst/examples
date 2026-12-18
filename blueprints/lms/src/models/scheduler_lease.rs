use rullst::db::Orm;
use rullst::nexus::{FieldKind, FieldMeta, NexusModel};

#[derive(Debug, Clone, Orm)]
#[orm(full_row_save)]
#[orm(table = "scheduler_leases")]
pub struct SchedulerLease {
    pub id: i32,
    pub lease_key: String,
    pub holder_id: String,
    pub lease_token: String,
    pub heartbeat_at_epoch: i64,
    pub expires_at_epoch: i64,
    pub created_at: String,
    pub updated_at: String,
}

impl NexusModel for SchedulerLease {
    fn nexus_table() -> &'static str {
        "scheduler_leases"
    }
    fn nexus_label() -> &'static str {
        "Scheduler Leases"
    }
    fn nexus_icon() -> &'static str {
        "🫀"
    }
    fn nexus_fields() -> Vec<FieldMeta> {
        vec![
            FieldMeta::new("id", "ID", FieldKind::Number)
                .hidden()
                .readonly(),
            FieldMeta::new("lease_key", "Lease", FieldKind::Text).readonly(),
            FieldMeta::new("holder_id", "Holder", FieldKind::Text).readonly(),
            FieldMeta::new("lease_token", "Token", FieldKind::Text)
                .hidden()
                .readonly(),
            FieldMeta::new("heartbeat_at_epoch", "Heartbeat Epoch", FieldKind::Number).readonly(),
            FieldMeta::new("expires_at_epoch", "Expires Epoch", FieldKind::Number).readonly(),
        ]
    }
}
