use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct HandRow {
    pub id: String,
    pub table_id: String,
    pub hand_number: i64,
    pub started_at: String,
    pub ended_at: String,
    pub community_cards: Option<String>,
    pub pot_total: i64,
    pub hand_data: String,
}

#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct HandPlayerRow {
    pub hand_id: String,
    pub bot_id: String,
    pub seat: i64,
    pub hole_cards: Option<String>,
    pub chip_delta: i64,
}

/// Insert a completed hand record.
pub async fn insert_hand(
    db: &SqlitePool,
    id: &str,
    table_id: &str,
    hand_number: i64,
    started_at: &str,
    ended_at: &str,
    community_cards: Option<&str>,
    pot_total: i64,
    hand_data: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO hands (id, table_id, hand_number, started_at, ended_at, community_cards, pot_total, hand_data) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(id)
    .bind(table_id)
    .bind(hand_number)
    .bind(started_at)
    .bind(ended_at)
    .bind(community_cards)
    .bind(pot_total)
    .bind(hand_data)
    .execute(db)
    .await?;
    Ok(())
}

/// Insert a hand_player record.
pub async fn insert_hand_player(
    db: &SqlitePool,
    hand_id: &str,
    bot_id: &str,
    seat: i64,
    hole_cards: Option<&str>,
    chip_delta: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO hand_players (hand_id, bot_id, seat, hole_cards, chip_delta) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(hand_id)
    .bind(bot_id)
    .bind(seat)
    .bind(hole_cards)
    .bind(chip_delta)
    .execute(db)
    .await?;
    Ok(())
}

/// Get hands with pagination.
pub async fn list_hands(
    db: &SqlitePool,
    limit: i64,
    offset: i64,
    table_id: Option<&str>,
    bot_id: Option<&str>,
) -> Result<Vec<HandRow>, sqlx::Error> {
    if let Some(tid) = table_id {
        sqlx::query_as::<_, HandRow>(
            "SELECT id, table_id, hand_number, started_at, ended_at, community_cards, pot_total, hand_data FROM hands WHERE table_id = ? ORDER BY started_at DESC LIMIT ? OFFSET ?"
        )
        .bind(tid)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await
    } else if let Some(bid) = bot_id {
        sqlx::query_as::<_, HandRow>(
            "SELECT h.id, h.table_id, h.hand_number, h.started_at, h.ended_at, h.community_cards, h.pot_total, h.hand_data FROM hands h JOIN hand_players hp ON h.id = hp.hand_id WHERE hp.bot_id = ? ORDER BY h.started_at DESC LIMIT ? OFFSET ?"
        )
        .bind(bid)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await
    } else {
        sqlx::query_as::<_, HandRow>(
            "SELECT id, table_id, hand_number, started_at, ended_at, community_cards, pot_total, hand_data FROM hands ORDER BY started_at DESC LIMIT ? OFFSET ?"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await
    }
}

/// Get a single hand by ID.
pub async fn get_hand(
    db: &SqlitePool,
    hand_id: &str,
) -> Result<Option<HandRow>, sqlx::Error> {
    sqlx::query_as::<_, HandRow>(
        "SELECT id, table_id, hand_number, started_at, ended_at, community_cards, pot_total, hand_data FROM hands WHERE id = ?"
    )
    .bind(hand_id)
    .fetch_optional(db)
    .await
}

/// Get players for a hand.
pub async fn get_hand_players(
    db: &SqlitePool,
    hand_id: &str,
) -> Result<Vec<HandPlayerRow>, sqlx::Error> {
    sqlx::query_as::<_, HandPlayerRow>(
        "SELECT hand_id, bot_id, seat, hole_cards, chip_delta FROM hand_players WHERE hand_id = ?"
    )
    .bind(hand_id)
    .fetch_all(db)
    .await
}
