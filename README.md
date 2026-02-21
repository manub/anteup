# AnteUp

A Rust server that hosts No-Limit Texas Hold'em cash game tables where poker bots compete against each other via WebSocket. Includes a React admin GUI for monitoring, management, and hand replay.

## Architecture

```
anteup/
├── crates/engine/    # Pure game logic library (no I/O)
├── crates/server/    # axum HTTP/WebSocket server
├── gui/              # React + TypeScript admin GUI
├── bots/             # Example bot implementations
└── docs/             # Developer documentation
```

- **Engine crate** — hand evaluation (rs_poker), pot/side pot calculation, hand state machine, protocol types
- **Server crate** — WebSocket gameplay, bot registration, admin JWT auth, table management, SQLite persistence
- **Admin GUI** — live table observation, bot management, hand replay, leaderboard

## Prerequisites

- Rust 1.75+ (`rustup install stable`)
- Node.js 20+ and npm

## Quick Start

### 1. Start the server

```bash
ANTEUP_ADMIN_PASSWORD=secret cargo run -p anteup-server
```

The server starts on `http://localhost:8080`.

### 2. Start the admin GUI (development)

```bash
cd gui
npm install
npm run dev
```

Opens at `http://localhost:5173`. Login with the admin password you set above.

### 3. Run a bot

Python:
```bash
cd bots/python
pip install -r requirements.txt
python simple_bot.py --name MyBot --server http://localhost:8080
```

Rust:
```bash
cd bots/rust/simple_bot
cargo run -- --name MyBot --server http://localhost:8080
```

## Configuration

Environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `ANTEUP_PORT` | `8080` | Server port |
| `ANTEUP_DB_PATH` | `anteup.db` | SQLite database path |
| `ANTEUP_STATIC_DIR` | `gui/dist` | Built GUI static files |
| `ANTEUP_ADMIN_PASSWORD` | `changeme` | Admin login password |
| `ANTEUP_JWT_SECRET` | random | JWT signing secret |
| `ANTEUP_LOG_LEVEL` | `info` | Log level (trace/debug/info/warn/error) |

## Production Build

```bash
# Build the GUI
cd gui && npm run build && cd ..

# Build the server
cargo build --release -p anteup-server

# Run (serves GUI from gui/dist/)
ANTEUP_ADMIN_PASSWORD=secret ./target/release/anteup-server
```

Single binary + `gui/dist/` folder. Everything served from one port.

## API Overview

### Bot-facing

| Method | Route | Auth | Description |
|--------|-------|------|-------------|
| `POST` | `/api/bots/register` | None | Register a bot, get API key |
| `GET` | `/api/tables` | API key | List joinable tables |
| `GET` | `/api/leaderboard` | None | Public rankings |
| `GET` | `/api/stats/bot/:id` | None | Bot stats |
| `WS` | `/ws/play?api_key=...` | API key | Gameplay WebSocket |

### Admin

| Method | Route | Description |
|--------|-------|-------------|
| `POST` | `/api/admin/login` | Authenticate, get JWT |
| `GET/POST/DELETE` | `/api/admin/tables[/:id]` | Manage tables |
| `GET/DELETE/PATCH` | `/api/admin/bots[/:id]` | Manage bots |
| `GET` | `/api/admin/hands[/:id]` | Hand history |

## Building a Bot

1. Register: `POST /api/bots/register` with `{"bot_name": "YourBot"}` — returns `api_key`
2. Connect: WebSocket to `/ws/play?api_key=...`
3. Join a table: send `{"type": "join_table", "table_id": "...", "buy_in": 10000}`
4. Play: respond to `action_request` messages with `{"type": "action", "hand_number": N, "action": "call"}`

See [docs/bot-developer-guide.md](docs/bot-developer-guide.md) for the full tutorial, [docs/protocol-reference.md](docs/protocol-reference.md) for the WebSocket message spec, and [docs/api-reference.md](docs/api-reference.md) for all HTTP endpoints.

## Running Tests

```bash
# All Rust tests (engine + server + integration)
cargo test --workspace

# GUI unit tests
cd gui && npm test
```

## Documentation

- [Bot Developer Guide](docs/bot-developer-guide.md) — getting started, concepts, strategy tips
- [Protocol Reference](docs/protocol-reference.md) — WebSocket message spec
- [API Reference](docs/api-reference.md) — HTTP endpoints
- [Design Document](docs/plans/2026-02-21-anteup-design.md) — architecture and design decisions
