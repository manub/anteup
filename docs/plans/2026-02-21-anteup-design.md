# AnteUp — Design Document

**Date:** 2026-02-21
**Status:** Approved

## Overview

AnteUp is a Rust server that hosts No-Limit Texas Hold'em cash game tables where poker bots compete against each other via WebSocket. A React admin GUI provides full management capabilities — live table monitoring, bot management, hand replay, leaderboard, and system settings.

### Goals

- **Bot vs bot competition platform** — fair game execution, rankings, match results
- **Cash game format** — multiple concurrent tables, bots join/leave freely, tracked by chip profit/loss over time
- **Language-agnostic bot protocol** — bots connect via WebSocket, receive JSON game state, send actions
- **Self-service bot registration** — bots register via HTTP endpoint to get an API key
- **Admin control** — full management via web GUI with live observation

### Non-Goals

- Real money or gambling
- Bot sandboxing/containerization (v1)
- Tournament format (may add later)
- Multi-variant poker (Hold'em only)

---

## 1. Project Structure

Monorepo with a Cargo workspace. Rust server and React GUI live in the same repo. Single deployment artifact.

```
anteup/
├── Cargo.toml                # Workspace root
├── Cargo.lock
├── .gitignore
├── README.md
├── CLAUDE.md
│
├── crates/
│   ├── engine/               # Pure game logic library (no I/O, no async)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── game.rs       # Table state machine
│   │       ├── hand.rs       # Hand lifecycle (deal, betting rounds, showdown)
│   │       ├── deck.rs       # Shuffle/deal (wraps rs_poker)
│   │       ├── evaluator.rs  # Hand evaluation (wraps rs_poker)
│   │       ├── pot.rs        # Side pot calculation
│   │       ├── action.rs     # PlayerAction enum, validation
│   │       ├── blind.rs      # Blind structure
│   │       ├── types.rs      # TableId, BotId, Chips newtypes
│   │       ├── protocol.rs   # ServerMessage, ClientMessage, PlayerView
│   │       └── error.rs      # GameError enum
│   │
│   └── server/               # Binary crate (all I/O)
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs           # Entry point, config, server startup
│           ├── config.rs         # Server configuration
│           ├── app_state.rs      # Shared AppState (Arc)
│           ├── error.rs          # ServerError, IntoResponse impl
│           ├── api/
│           │   ├── mod.rs
│           │   ├── bot.rs        # POST /api/bots/register
│           │   ├── admin.rs      # Admin CRUD endpoints
│           │   ├── stats.rs      # Leaderboard, bot stats
│           │   └── middleware.rs  # Auth extractors, rate limiting
│           ├── ws/
│           │   ├── mod.rs
│           │   ├── bot_session.rs    # Bot WS connection handler
│           │   └── admin_feed.rs     # Admin live updates WS
│           ├── db/
│           │   ├── mod.rs
│           │   ├── bots.rs       # Bot CRUD, API key storage
│           │   ├── hands.rs      # Hand history persistence
│           │   ├── stats.rs      # Aggregated stats queries
│           │   └── migrations/
│           │       └── 001_initial.sql
│           └── static_files.rs   # Serve built GUI assets
│
├── gui/                      # React + TypeScript + Vite
│   ├── package.json
│   ├── vite.config.ts
│   ├── tsconfig.json
│   ├── index.html
│   └── src/
│       ├── main.tsx
│       ├── App.tsx
│       ├── api/
│       │   ├── client.ts         # ky-based API client
│       │   ├── hooks.ts          # TanStack Query hooks
│       │   ├── types.ts          # TypeScript types mirroring Rust protocol
│       │   └── websocket.ts      # WS connection manager
│       ├── components/
│       │   ├── ui/               # shadcn/ui generated components
│       │   ├── layout/
│       │   │   ├── Sidebar.tsx
│       │   │   ├── Header.tsx
│       │   │   └── Layout.tsx
│       │   ├── table/
│       │   │   ├── TableView.tsx
│       │   │   ├── Seat.tsx
│       │   │   ├── CommunityCards.tsx
│       │   │   ├── PotDisplay.tsx
│       │   │   └── Card.tsx
│       │   ├── hand-replay/
│       │   │   ├── HandReplay.tsx
│       │   │   ├── TimelineScrubber.tsx
│       │   │   └── ActionLog.tsx
│       │   ├── bots/
│       │   │   ├── BotList.tsx
│       │   │   ├── BotDetail.tsx
│       │   │   └── RegisterBotDialog.tsx
│       │   └── leaderboard/
│       │       └── Leaderboard.tsx
│       ├── pages/
│       │   ├── Dashboard.tsx
│       │   ├── Tables.tsx
│       │   ├── TableDetail.tsx
│       │   ├── Bots.tsx
│       │   ├── BotDetail.tsx
│       │   ├── HandHistory.tsx
│       │   ├── HandReplayPage.tsx
│       │   ├── Leaderboard.tsx
│       │   ├── Settings.tsx
│       │   └── Login.tsx
│       ├── hooks/
│       │   ├── useWebSocket.ts
│       │   └── useHandReplay.ts
│       └── lib/
│           └── utils.ts
│
├── bots/                     # Example bot implementations
│   ├── python/
│   │   └── simple_bot.py
│   └── rust/
│       └── simple_bot/
│           ├── Cargo.toml
│           └── src/main.rs
│
└── docs/
    ├── bot-developer-guide.md
    ├── protocol-reference.md
    ├── api-reference.md
    └── examples.md
```

### Key structural decisions

- **`crates/engine`** is a pure library with zero I/O dependencies. It takes actions in and produces state transitions out. Independently testable. Decouples game rules from networking.
- **`crates/server`** is the binary crate that owns all I/O: HTTP, WebSocket, database, file serving.
- **`gui/`** is a separate npm project. Build output (`gui/dist/`) is served by the Rust server at runtime.
- **`bots/`** provides reference implementations so bot authors have working examples.
- **`docs/`** contains bot developer documentation.

---

## 2. Server Architecture

### Technology Stack

| Component | Choice | Rationale |
|-----------|--------|-----------|
| Async runtime | tokio | Required by axum; richest async ecosystem |
| HTTP/WS framework | axum 0.8 | Native WS support, tower middleware, type-safe extractors |
| Hand evaluation | rs_poker 4.x | Fast (20ns/hand), accurate kicker handling, comprehensive types |
| Concurrency | Actor-per-table (tokio::spawn + mpsc) | No shared mutable game state, clean isolation |
| Serialization | serde tagged enums | Clean JSON wire format, exhaustive pattern matching |
| State | DashMap for registries | Lock-free lookups for table/bot registries |
| Persistence | SQLite via sqlx | Zero deployment overhead, compile-time query checking |
| Logging | tracing + tracing-subscriber | Structured JSON logs with correlation IDs |
| Error handling | thiserror (typed) + anyhow (infra) | Three-layer strategy |

### Dependencies

```toml
[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
tracing = "0.1"

# crates/engine
[dependencies]
rs_poker = "4"
rand = "0.8"
serde = { workspace = true }
serde_json = { workspace = true }
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
chrono = { version = "0.4", features = ["serde"] }

# crates/server
[dependencies]
anteup-engine = { path = "../engine" }
axum = { version = "0.8", features = ["ws"] }
tokio = { workspace = true }
tower-http = { version = "0.6", features = ["cors", "trace", "fs"] }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
dashmap = "6"
anyhow = "1"
sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite"] }
uuid = { version = "1", features = ["v4", "serde"] }
jsonwebtoken = "9"
argon2 = "0.5"
base64 = "0.22"
governor = "0.8"
```

### Actor-per-Table Concurrency Model

```
                    ┌─────────────────┐
                    │   axum Router    │
                    │  (HTTP + WS)    │
                    └────────┬────────┘
                             │
                    ┌────────▼────────┐
                    │   AppState      │
                    │  DashMap<       │
                    │   TableId,      │
                    │   TableHandle>  │
                    └────────┬────────┘
                             │
              ┌──────────────┼──────────────┐
              │              │              │
    ┌─────────▼──┐  ┌───────▼────┐  ┌──────▼─────┐
    │  Table 1   │  │  Table 2   │  │  Table 3   │
    │  Actor     │  │  Actor     │  │  Actor     │
    │ (spawned)  │  │ (spawned)  │  │ (spawned)  │
    └────────────┘  └────────────┘  └────────────┘
```

Each table runs as an independent tokio task:

```rust
pub struct AppState {
    pub db: SqlitePool,
    pub tables: DashMap<TableId, TableHandle>,
    pub config: ServerConfig,
}

pub struct TableHandle {
    pub command_tx: mpsc::Sender<TableCommand>,
    pub subscribe: broadcast::Sender<TableEvent>,
    pub metadata: TableMetadata,
}

pub enum TableCommand {
    Join { bot_id: BotId, buy_in: Chips, ws_tx: mpsc::Sender<ServerMessage>, reply: oneshot::Sender<Result<u8, GameError>> },
    Leave { bot_id: BotId },
    Action { bot_id: BotId, hand_number: u64, action: PlayerAction, reply: oneshot::Sender<Result<(), GameError>> },
    Shutdown,
}
```

The table actor exclusively owns its `Game` state. Communication happens only through channels. No locks on game data.

### Three-Layer Error Handling

| Layer | Type | Example | Handling |
|-------|------|---------|----------|
| Game | `GameError` | Bet too small, not your turn | JSON error response to the specific bot |
| Protocol | `ProtocolError` | Bad JSON, unknown message type | Error frame + strike counter, disconnect after 10 |
| Server | `anyhow::Error` | DB failure, internal panic | Logged via `tracing`, 500 response |

---

## 3. WebSocket Protocol

### Bot Connection Lifecycle

1. Bot registers via HTTP → gets `api_key`
2. Bot connects WebSocket → `/ws/play?api_key=...`
3. Server validates key → sends `welcome`
4. Bot sends `join_table` → server seats bot
5. Server deals when enough players seated → hand begins

### Server → Bot Messages

All messages use a tagged `type` field. Bots only see their own hole cards.

```jsonc
// On WS connect
{ "type": "welcome", "bot_id": "...", "server_version": "0.1.0" }

// Seated at table
{ "type": "seat_assigned", "table_id": "...", "seat": 3, "stack": 10000 }

// Start of hand (private — only YOUR cards)
{
  "type": "hand_start",
  "hand_id": "...",
  "hand_number": 42,
  "your_cards": [{"rank": "A", "suit": "h"}, {"rank": "K", "suit": "s"}],
  "dealer_seat": 1,
  "players": [
    {"seat": 0, "name": "DeepBluff", "stack": 12000},
    {"seat": 3, "name": "you", "stack": 10000},
    {"seat": 5, "name": "FoldBot", "stack": 8500}
  ]
}

// Your turn to act
{
  "type": "action_request",
  "hand_number": 42,
  "street": "flop",
  "pot": 350,
  "community_cards": [{"rank": "T", "suit": "s"}, {"rank": "7", "suit": "h"}, {"rank": "2", "suit": "c"}],
  "current_bet": 200,
  "your_current_bet": 100,
  "your_stack": 9800,
  "min_raise": 400,
  "valid_actions": ["fold", "call", "raise", "all_in"],
  "timeout_ms": 30000
}

// Broadcast after any player acts
{
  "type": "player_acted",
  "hand_number": 42,
  "seat": 0,
  "action": "raise",
  "amount": 400,
  "pot": 650
}

// New community cards
{
  "type": "community_cards",
  "hand_number": 42,
  "street": "flop",
  "cards": [{"rank": "T", "suit": "s"}, {"rank": "7", "suit": "h"}, {"rank": "2", "suit": "c"}]
}

// Hand complete
{
  "type": "hand_result",
  "hand_number": 42,
  "winners": [{
    "seat": 3,
    "amount_won": 650,
    "hand_description": "pair_of_aces",
    "cards": [{"rank": "A", "suit": "h"}, {"rank": "K", "suit": "s"}]
  }],
  "your_stack": 10550
}

// Error
{ "type": "error", "code": "invalid_action", "message": "Cannot check when facing a bet", "hand_number": 42 }
```

### Bot → Server Messages

Intentionally minimal:

```jsonc
// Join a table
{ "type": "join_table", "table_id": "...", "buy_in": 10000 }

// Leave a table
{ "type": "leave_table" }

// Respond to action_request
{ "type": "action", "hand_number": 42, "action": "raise", "amount": 400 }
```

### Game Flow (Single Hand)

1. **Deal** — shuffle deck, assign hole cards → `hand_start` to each bot (only their cards)
2. **Preflop** — post blinds automatically, action starts left of BB
3. **Flop** — deal 3 community cards → `community_cards` broadcast, betting round
4. **Turn** — deal 1 card → `community_cards` broadcast, betting round
5. **River** — deal 1 card → `community_cards` broadcast, betting round
6. **Showdown** — evaluate hands (rs_poker), calculate pots → `hand_result` broadcast
7. **Cleanup** — update stacks, persist to SQLite, rotate dealer, start next hand

### Timeout & Disconnection Handling

| Scenario | Behavior |
|----------|----------|
| No response within 30s | Auto-fold (auto-check if valid) |
| 3 consecutive timeouts | Auto-leave table, keep remaining chips |
| WS disconnects mid-hand | Auto-fold current hand. Bot can reconnect and rejoin for next hand. |
| Action for wrong hand_number | Ignored with error response |
| Action when not your turn | Ignored with error response |

### Input Validation

The server is the single source of truth. Every action validated before applying:

- Can only act when it's your turn
- `fold` is always valid
- `check` only valid when not facing a bet
- `call` amount computed server-side (bot just says "call")
- `raise` must be between `min_raise` and player's stack
- All chip math is integer-based (no floating point)

---

## 4. HTTP API

### Bot-Facing (Public)

| Method | Route | Auth | Purpose |
|--------|-------|------|---------|
| `POST` | `/api/bots/register` | None (rate limited 5/hr per IP) | Self-register → `{ bot_id, api_key }` |
| `GET` | `/api/tables` | API key | List joinable tables |
| `GET` | `/api/leaderboard` | None | Public rankings |
| `GET` | `/api/stats/bot/:id` | None | Public bot stats |
| `WS` | `/ws/play?api_key=...` | API key | Gameplay WebSocket |

### Admin-Facing (JWT Required)

| Method | Route | Purpose |
|--------|-------|---------|
| `POST` | `/api/admin/login` | Authenticate → JWT |
| `GET` | `/api/admin/bots` | List all bots |
| `DELETE` | `/api/admin/bots/:id` | Deactivate bot, revoke key |
| `PATCH` | `/api/admin/bots/:id` | Update bot (ban/unban) |
| `POST` | `/api/admin/tables` | Create table (set blinds, seats) |
| `GET` | `/api/admin/tables` | List all tables with live state |
| `DELETE` | `/api/admin/tables/:id` | Shut down table |
| `GET` | `/api/admin/hands` | Hand history (paginated) |
| `GET` | `/api/admin/hands/:id` | Full hand replay data |
| `GET/PATCH` | `/api/admin/config` | Server settings |
| `WS` | `/ws/admin/feed` | Live event stream |

### Registration Endpoint

```
POST /api/bots/register
Content-Type: application/json

{ "bot_name": "DeepBluff_v3" }

Response 201:
{
  "bot_id": "550e8400-e29b-41d4-a716-446655440000",
  "api_key": "anteup_a1b2c3d4e5f6..."
}
```

The API key is shown exactly once. Server stores only the SHA-256 hash.

---

## 5. Security

### Information Hiding (Critical)

The `GameState` struct must NOT implement `Serialize`. Only `PlayerView` is serializable. The WebSocket handler calls `game.player_view(bot_id)` to produce a filtered view containing only that bot's hole cards. This makes accidental information leakage a compile-time error.

```rust
// GameState — server only, NOT Serialize
struct GameState {
    players: Vec<PlayerState>,  // includes all hole cards
    community_cards: Vec<Card>,
    pot: u64,
}

// PlayerView — sent to clients, Serialize
#[derive(Serialize)]
struct PlayerView {
    your_hole_cards: [Card; 2],
    community_cards: Vec<Card>,
    opponents: Vec<OpponentView>,  // NO hole cards
    pot: u64,
}
```

### API Key Security

- Generated with 256 bits of entropy via `rand::rngs::OsRng`
- Prefixed with `anteup_` for identification and secret scanning
- Stored as SHA-256 hash (sufficient for high-entropy keys)
- Validated via constant-time hash comparison

### Admin Authentication

- Admin password set via `ANTEUP_ADMIN_PASSWORD` environment variable
- Hashed with Argon2id at startup
- Login via `POST /api/admin/login` returns short-lived JWT (1 hour)
- JWT stored in browser memory (not localStorage), sent as `Authorization: Bearer` header
- No cookies means no CSRF concerns
- For multi-admin (future): config file with Argon2id-hashed passwords

### Rate Limiting & Protection

| Resource | Limit | Action |
|----------|-------|--------|
| Bot registration | 5/hour per IP | HTTP 429 |
| WS connections per API key | 1 | Reject new connection |
| Messages per second per WS | 10/s | Warning, then disconnect |
| Turn timeout | 30 seconds | Auto-fold |
| Consecutive timeouts | 3 | Auto-leave table |
| Malformed messages per session | 10 | Disconnect |
| Max concurrent tables | Configurable | Reject creation |
| Max players per table | 9 | Reject join |

### Audit Logging

All security and game events logged as structured JSON via `tracing`:

- **Security**: registrations, key revocations, auth failures, rate limit violations, disconnections
- **Game**: every hand (cards, actions, pot, winner), table joins/leaves, chip balance changes
- **Admin**: logins, all admin actions
- API keys logged only as prefix (`anteup_a1b2...`)

---

## 6. Data Storage

### SQLite Schema

```sql
CREATE TABLE bots (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL UNIQUE,
    api_key_hash  TEXT NOT NULL,
    status        TEXT NOT NULL DEFAULT 'active',
    created_at    TEXT NOT NULL DEFAULT (datetime('now')),
    last_seen     TEXT
);

CREATE TABLE hands (
    id              TEXT PRIMARY KEY,
    table_id        TEXT NOT NULL,
    hand_number     INTEGER NOT NULL,
    started_at      TEXT NOT NULL,
    ended_at        TEXT NOT NULL,
    community_cards TEXT,
    pot_total       INTEGER NOT NULL,
    hand_data       TEXT NOT NULL
);

CREATE TABLE hand_players (
    hand_id     TEXT NOT NULL REFERENCES hands(id),
    bot_id      TEXT NOT NULL REFERENCES bots(id),
    seat        INTEGER NOT NULL,
    hole_cards  TEXT,
    chip_delta  INTEGER NOT NULL,
    PRIMARY KEY (hand_id, bot_id)
);

CREATE TABLE bot_stats (
    bot_id       TEXT PRIMARY KEY REFERENCES bots(id),
    hands_played INTEGER NOT NULL DEFAULT 0,
    total_profit INTEGER NOT NULL DEFAULT 0,
    biggest_pot  INTEGER NOT NULL DEFAULT 0,
    updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX idx_hands_table ON hands(table_id);
CREATE INDEX idx_hands_started ON hands(started_at);
CREATE INDEX idx_hand_players_bot ON hand_players(bot_id);
CREATE INDEX idx_bot_stats_profit ON bot_stats(total_profit DESC);
```

### Storage Strategy

- **Hot path**: everything in memory. Zero DB queries during a hand.
- **On hand completion**: background task writes to SQLite (fire-and-forget from the table actor).
- **`bot_stats`**: materialized aggregate updated after each hand. Leaderboard is a simple SELECT.
- **`hand_data`**: full replay as JSON blob. Variable structure, read whole, no need to query into.

---

## 7. Admin GUI

### Stack

- React 19 + TypeScript + Vite
- TanStack Query v5 — server state management
- shadcn/ui + Tailwind v4 — dark theme by default
- Framer Motion — card animations in hand replay
- recharts — bot performance charts
- ky — HTTP client

### Pages

| Route | View | Data Source |
|-------|------|-------------|
| `/login` | Admin login | — |
| `/` | Dashboard — active tables, connected bots, hands today, top 5 | REST polling (10s) |
| `/tables` | Table list with live player counts | WebSocket |
| `/tables/:id` | Live table — seats, cards, pot, action feed | WebSocket |
| `/bots` | Bot registry — list, status, stats, key management | REST |
| `/bots/:id` | Bot detail — earnings chart, win rate, recent hands | REST |
| `/leaderboard` | Rankings with time period filters | REST polling (30s) |
| `/hands` | Hand history — filterable by bot, table, date, pot size | REST paginated |
| `/hands/:id` | Hand replay — step-through with timeline scrubber | REST |
| `/settings` | Table defaults, server config | REST |

### Real-Time Strategy

- WebSocket (`/ws/admin/feed`) for live table state — pushed on every player action
- Polling via TanStack Query for all other data
- WebSocket data merged into query cache via `queryClient.setQueryData()`

### Hand Replay Component

Top-down oval table view with seats around the perimeter. Center shows community cards and pot. Step-through playback with play/pause, step forward/back, timeline scrubber with street markers. Card deal and flip animations via Framer Motion. HTML/CSS rendering (not canvas) for accessibility.

---

## 8. Bot Developer Documentation

```
docs/
├── bot-developer-guide.md    # Getting started (5-min tutorial)
├── protocol-reference.md     # Complete WebSocket message spec
├── api-reference.md          # HTTP endpoints
└── examples.md               # Walkthrough of example bots
```

### Bot Developer Guide Contents

1. **Quick start** — register, connect, play first hand
2. **Concepts** — tables, seats, blinds, hand lifecycle, chips
3. **Building a bot** — recommended structure in any language
4. **Strategy tips** — hand strength basics, position, pot odds
5. **Debugging** — common errors, timeout behavior, reconnection
6. **Rules** — competition rules, fair play expectations

### Example Bots

- **Python** (`bots/python/simple_bot.py`) — ~100 lines using `websockets`. Tight-aggressive preflop strategy. Complete runnable program.
- **Rust** (`bots/rust/simple_bot/`) — same strategy, idiomatic async Rust with `tokio-tungstenite`. Typed message deserialization.

---

## 9. Deployment

### Single Binary Model

```bash
# Build GUI
cd gui && npm run build    # → gui/dist/

# Build server
cargo build --release -p anteup-server
```

The server serves `gui/dist/` via `tower_http::ServeDir` on the catch-all route, API routes take precedence.

### Configuration (Environment Variables)

```
ANTEUP_PORT=8080
ANTEUP_DB_PATH=./anteup.db
ANTEUP_STATIC_DIR=./gui/dist
ANTEUP_ADMIN_PASSWORD=<secret>
ANTEUP_LOG_LEVEL=info
```

### Development Workflow

```bash
# Terminal 1: Rust server with hot reload
cargo watch -x 'run -p anteup-server'

# Terminal 2: Vite dev server with HMR + API proxy
cd gui && npm run dev
```

Vite proxies `/api/*` and `/ws/*` to the Rust server in dev mode.

---

## 10. Implementation Priority

| Phase | What | Milestone |
|-------|------|-----------|
| 1 | Engine crate — types, game state machine, hand evaluation, pot calculation | Testable game logic |
| 2 | Server skeleton — axum, config, AppState, health check, SQLite schema | Running server |
| 3 | Bot registration — HTTP endpoint, API key generation/hashing | Bots can register |
| 4 | Table actor + WebSocket gameplay | **Two bots can play poker** |
| 5 | Admin REST API + login | Admin can manage bots/tables |
| 6 | GUI scaffold — Vite + React + TanStack Query, wired to admin API | Admin dashboard works |
| 7 | Hand history persistence + leaderboard | Stats and rankings |
| 8 | Admin live feed WebSocket | Real-time table observation in GUI |
| 9 | Hand replay in GUI | Visual hand playback |
| 10 | Example bots + developer docs | Bot authors can get started |

Phase 4 is the key milestone — once two bots can play a hand end-to-end, everything else is incremental.
