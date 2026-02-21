use sqlx::{FromRow, SqlitePool};
use uuid::Uuid;

/// A bot row from the database.
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct BotRow {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing)]
    pub api_key_hash: String,
    pub status: String,
    pub created_at: String,
    pub last_seen: Option<String>,
}

/// Insert a new bot into the database.
pub async fn insert_bot(
    db: &SqlitePool,
    id: &Uuid,
    name: &str,
    api_key_hash: &str,
) -> Result<(), sqlx::Error> {
    let id_str = id.to_string();
    sqlx::query(
        "INSERT INTO bots (id, name, api_key_hash) VALUES (?, ?, ?)"
    )
    .bind(&id_str)
    .bind(name)
    .bind(api_key_hash)
    .execute(db)
    .await?;

    // Also create the initial stats row
    sqlx::query(
        "INSERT INTO bot_stats (bot_id) VALUES (?)"
    )
    .bind(&id_str)
    .execute(db)
    .await?;

    Ok(())
}

/// Find a bot by API key hash.
pub async fn find_bot_by_key_hash(
    db: &SqlitePool,
    api_key_hash: &str,
) -> Result<Option<BotRow>, sqlx::Error> {
    let row = sqlx::query_as::<_, BotRow>(
        "SELECT id, name, api_key_hash, status, created_at, last_seen FROM bots WHERE api_key_hash = ? AND status = 'active'"
    )
    .bind(api_key_hash)
    .fetch_optional(db)
    .await?;
    Ok(row)
}

/// Check if a bot name already exists.
pub async fn bot_name_exists(
    db: &SqlitePool,
    name: &str,
) -> Result<bool, sqlx::Error> {
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM bots WHERE name = ?"
    )
    .bind(name)
    .fetch_one(db)
    .await?;
    Ok(count.0 > 0)
}

/// Update bot's last_seen timestamp.
pub async fn update_last_seen(
    db: &SqlitePool,
    bot_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE bots SET last_seen = datetime('now') WHERE id = ?"
    )
    .bind(bot_id)
    .execute(db)
    .await?;
    Ok(())
}

/// List all bots.
pub async fn list_bots(db: &SqlitePool) -> Result<Vec<BotRow>, sqlx::Error> {
    sqlx::query_as::<_, BotRow>(
        "SELECT id, name, api_key_hash, status, created_at, last_seen FROM bots ORDER BY created_at DESC"
    )
    .fetch_all(db)
    .await
}

/// Get a single bot by ID.
pub async fn get_bot(db: &SqlitePool, bot_id: &str) -> Result<Option<BotRow>, sqlx::Error> {
    sqlx::query_as::<_, BotRow>(
        "SELECT id, name, api_key_hash, status, created_at, last_seen FROM bots WHERE id = ?"
    )
    .bind(bot_id)
    .fetch_optional(db)
    .await
}

/// Deactivate a bot (revoke key).
pub async fn deactivate_bot(db: &SqlitePool, bot_id: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE bots SET status = 'deactivated' WHERE id = ? AND status = 'active'"
    )
    .bind(bot_id)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Update bot status (ban/unban).
pub async fn update_bot_status(
    db: &SqlitePool,
    bot_id: &str,
    status: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE bots SET status = ? WHERE id = ?"
    )
    .bind(status)
    .bind(bot_id)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}
