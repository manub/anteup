use std::sync::Arc;

use dashmap::DashMap;
use sqlx::SqlitePool;

use anteup_engine::types::{BotId, TableId};

use crate::config::ServerConfig;
use crate::table_handle::TableHandle;

/// Shared application state passed to all handlers.
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub tables: Arc<DashMap<TableId, TableHandle>>,
    pub bot_connections: Arc<DashMap<BotId, ()>>,
    pub config: Arc<ServerConfig>,
}

impl AppState {
    pub fn new(db: SqlitePool, config: ServerConfig) -> Self {
        Self {
            db,
            tables: Arc::new(DashMap::new()),
            bot_connections: Arc::new(DashMap::new()),
            config: Arc::new(config),
        }
    }
}
