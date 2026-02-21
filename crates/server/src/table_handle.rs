use anteup_engine::types::{TableConfig, TableId};
use tokio::sync::mpsc;

use crate::table_actor::{self, TableCommand};

/// Handle to communicate with a running table actor.
#[derive(Debug, Clone)]
pub struct TableHandle {
    pub table_id: TableId,
    pub config: TableConfig,
    pub command_tx: mpsc::Sender<TableCommand>,
}

impl TableHandle {
    /// Spawn a new table actor and return a handle to it.
    pub fn spawn(table_id: TableId, config: TableConfig) -> Self {
        let (tx, rx) = mpsc::channel(256);

        let actor_config = config.clone();
        tokio::spawn(async move {
            table_actor::table_loop(table_id, actor_config, rx).await;
        });

        Self {
            table_id,
            config,
            command_tx: tx,
        }
    }
}
