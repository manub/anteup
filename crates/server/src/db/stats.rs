use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct BotStatsRow {
    pub bot_id: String,
    pub hands_played: i64,
    pub total_profit: i64,
    pub biggest_pot: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LeaderboardEntry {
    pub bot_id: String,
    pub bot_name: String,
    pub hands_played: i64,
    pub total_profit: i64,
    pub biggest_pot: i64,
}

/// Update bot stats after a hand.
pub async fn update_bot_stats(
    db: &SqlitePool,
    bot_id: &str,
    chip_delta: i64,
    pot_total: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE bot_stats SET hands_played = hands_played + 1, total_profit = total_profit + ?, biggest_pot = MAX(biggest_pot, ?), updated_at = datetime('now') WHERE bot_id = ?"
    )
    .bind(chip_delta)
    .bind(pot_total)
    .bind(bot_id)
    .execute(db)
    .await?;
    Ok(())
}

/// Get bot stats.
pub async fn get_bot_stats(
    db: &SqlitePool,
    bot_id: &str,
) -> Result<Option<BotStatsRow>, sqlx::Error> {
    sqlx::query_as::<_, BotStatsRow>(
        "SELECT bot_id, hands_played, total_profit, biggest_pot, updated_at FROM bot_stats WHERE bot_id = ?"
    )
    .bind(bot_id)
    .fetch_optional(db)
    .await
}

/// Get leaderboard.
pub async fn get_leaderboard(
    db: &SqlitePool,
    limit: i64,
) -> Result<Vec<LeaderboardEntry>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, i64, i64, i64)>(
        "SELECT bs.bot_id, b.name, bs.hands_played, bs.total_profit, bs.biggest_pot FROM bot_stats bs JOIN bots b ON bs.bot_id = b.id WHERE b.status = 'active' ORDER BY bs.total_profit DESC LIMIT ?"
    )
    .bind(limit)
    .fetch_all(db)
    .await?;

    Ok(rows.into_iter().map(|(bot_id, bot_name, hands_played, total_profit, biggest_pot)| {
        LeaderboardEntry {
            bot_id,
            bot_name,
            hands_played,
            total_profit,
            biggest_pot,
        }
    }).collect())
}
