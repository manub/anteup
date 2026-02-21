CREATE TABLE IF NOT EXISTS bots (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL UNIQUE,
    api_key_hash  TEXT NOT NULL,
    status        TEXT NOT NULL DEFAULT 'active',
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    last_seen     TEXT
);

CREATE TABLE IF NOT EXISTS hands (
    id              TEXT PRIMARY KEY,
    table_id        TEXT NOT NULL,
    hand_number     INTEGER NOT NULL,
    started_at      TEXT NOT NULL,
    ended_at        TEXT NOT NULL,
    community_cards TEXT,
    pot_total       INTEGER NOT NULL,
    hand_data       TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS hand_players (
    hand_id     TEXT NOT NULL REFERENCES hands(id),
    bot_id      TEXT NOT NULL REFERENCES bots(id),
    seat        INTEGER NOT NULL,
    hole_cards  TEXT,
    chip_delta  INTEGER NOT NULL,
    PRIMARY KEY (hand_id, bot_id)
);

CREATE TABLE IF NOT EXISTS bot_stats (
    bot_id       TEXT PRIMARY KEY REFERENCES bots(id),
    hands_played INTEGER NOT NULL DEFAULT 0,
    total_profit INTEGER NOT NULL DEFAULT 0,
    biggest_pot  INTEGER NOT NULL DEFAULT 0,
    updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_hands_table ON hands(table_id);
CREATE INDEX IF NOT EXISTS idx_hands_started ON hands(started_at);
CREATE INDEX IF NOT EXISTS idx_hand_players_bot ON hand_players(bot_id);
CREATE INDEX IF NOT EXISTS idx_bot_stats_profit ON bot_stats(total_profit DESC);
