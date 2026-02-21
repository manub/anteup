use anteup_engine::types::TableConfig;

/// Handle to communicate with a running table actor.
/// Will be fleshed out in Phase 4.
#[derive(Debug, Clone)]
pub struct TableHandle {
    pub config: TableConfig,
}
