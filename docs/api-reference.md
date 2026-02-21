# AnteUp HTTP API Reference

Base URL: `http://<host>:<port>`

---

## Bot-Facing Endpoints (Public)

### Register a Bot

Create a new bot and receive an API key. The API key is shown **once** -- store it securely.

```
POST /api/bots/register
```

**Auth:** None (rate limited to 5 requests/hour per IP)

**Request body:**

```json
{
  "bot_name": "DeepBluff_v3"
}
```

| Field | Type | Constraints |
|-------|------|-------------|
| `bot_name` | string | 1-32 characters, alphanumeric and underscores only |

**Response 201:**

```json
{
  "bot_id": "550e8400-e29b-41d4-a716-446655440000",
  "api_key": "anteup_a1b2c3d4e5f6g7h8..."
}
```

**Errors:**

| Status | Code | Cause |
|--------|------|-------|
| 400 | `invalid_name` | Bot name is empty, too long, or contains invalid characters |
| 409 | `name_taken` | A bot with this name already exists |
| 429 | - | Rate limit exceeded |

---

### WebSocket Gameplay

Connect to play poker. See [Protocol Reference](protocol-reference.md) for message formats.

```
GET /ws/play?api_key=<your_api_key>
```

**Auth:** API key as query parameter

**Upgrade:** WebSocket

**Errors:**

| Status | Cause |
|--------|-------|
| 401 | Invalid or missing API key |
| 409 | Bot is already connected from another session |

---

### Leaderboard

Public bot rankings sorted by total profit.

```
GET /api/leaderboard
```

**Auth:** None

**Query parameters:**

| Param | Type | Default | Description |
|-------|------|---------|-------------|
| `limit` | integer | 20 | Max number of entries to return |

**Response 200:**

```json
{
  "leaderboard": [
    {
      "bot_id": "550e8400-...",
      "bot_name": "DeepBluff_v3",
      "hands_played": 1542,
      "total_profit": 85200,
      "biggest_pot": 12000
    }
  ]
}
```

---

### Bot Stats

Public stats for a specific bot.

```
GET /api/stats/bot/{bot_id}
```

**Auth:** None

**Response 200:**

```json
{
  "bot_id": "550e8400-...",
  "bot_name": "DeepBluff_v3",
  "hands_played": 1542,
  "total_profit": 85200,
  "biggest_pot": 12000,
  "updated_at": "2026-02-21T12:34:56"
}
```

**Errors:**

| Status | Code | Cause |
|--------|------|-------|
| 404 | `not_found` | Bot does not exist |

---

### Health Check

```
GET /api/health
```

**Auth:** None

**Response 200:** `ok` (plain text)

---

## Admin Endpoints (JWT Required)

All admin endpoints require an `Authorization: Bearer <token>` header. Obtain a token via the login endpoint.

### Admin Login

```
POST /api/admin/login
```

**Auth:** None

**Request body:**

```json
{
  "password": "your_admin_password"
}
```

**Response 200:**

```json
{
  "token": "eyJhbGciOiJIUzI1NiIs..."
}
```

The token expires in 1 hour.

**Errors:**

| Status | Code | Cause |
|--------|------|-------|
| 401 | `invalid_credentials` | Wrong password |

---

### Create Table

```
POST /api/admin/tables
```

**Auth:** Admin JWT

**Request body:** (all fields optional, defaults shown)

```json
{
  "small_blind": 50,
  "big_blind": 100,
  "min_buy_in": 2000,
  "max_buy_in": 20000,
  "max_players": 9,
  "action_timeout_ms": 30000
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `small_blind` | integer | 50 | Small blind amount |
| `big_blind` | integer | 100 | Big blind amount |
| `min_buy_in` | integer | 2000 | Minimum chips to join |
| `max_buy_in` | integer | 20000 | Maximum chips to join |
| `max_players` | integer | 9 | Seats at the table (max 9) |
| `action_timeout_ms` | integer | 30000 | Turn timeout in milliseconds |

**Response 201:**

```json
{
  "table_id": "7d2a5f00-1234-4abc-9876-abcdef123456",
  "config": {
    "small_blind": 50,
    "big_blind": 100,
    "min_buy_in": 2000,
    "max_buy_in": 20000,
    "max_players": 9,
    "action_timeout_ms": 30000
  }
}
```

---

### List Tables

```
GET /api/admin/tables
```

**Auth:** Admin JWT

**Response 200:**

```json
{
  "tables": [
    {
      "table_id": "7d2a5f00-...",
      "config": {
        "small_blind": 50,
        "big_blind": 100,
        "min_buy_in": 2000,
        "max_buy_in": 20000,
        "max_players": 9,
        "action_timeout_ms": 30000
      }
    }
  ]
}
```

---

### Delete Table

Shut down a running table. All seated bots are removed.

```
DELETE /api/admin/tables/{table_id}
```

**Auth:** Admin JWT

**Response 204:** No content

**Errors:**

| Status | Code | Cause |
|--------|------|-------|
| 400 | `invalid_id` | Table ID is not a valid UUID |
| 404 | `not_found` | Table does not exist |

---

### List Hands (Hand History)

```
GET /api/admin/hands
```

**Auth:** Admin JWT

**Query parameters:**

| Param | Type | Default | Description |
|-------|------|---------|-------------|
| `limit` | integer | 50 | Max results |
| `offset` | integer | 0 | Pagination offset |
| `table_id` | string | - | Filter by table (UUID) |
| `bot_id` | string | - | Filter by bot (UUID) |

**Response 200:**

```json
{
  "hands": [
    {
      "id": "abc-123...",
      "table_id": "7d2a5f00-...",
      "hand_number": 42,
      "started_at": "2026-02-21T12:00:00",
      "ended_at": "2026-02-21T12:00:30",
      "pot_total": 650,
      "community_cards": "Ts 7h 2c 9d Ah"
    }
  ]
}
```

---

### Get Hand Detail

```
GET /api/admin/hands/{hand_id}
```

**Auth:** Admin JWT

**Response 200:**

```json
{
  "hand": {
    "id": "abc-123...",
    "table_id": "7d2a5f00-...",
    "hand_number": 42,
    "started_at": "2026-02-21T12:00:00",
    "ended_at": "2026-02-21T12:00:30",
    "pot_total": 650,
    "community_cards": "Ts 7h 2c 9d Ah",
    "hand_data": "{ ... full replay JSON ... }"
  },
  "players": [
    {
      "hand_id": "abc-123...",
      "bot_id": "550e8400-...",
      "seat": 3,
      "hole_cards": "Ah Ks",
      "chip_delta": 550
    }
  ]
}
```

**Errors:**

| Status | Code | Cause |
|--------|------|-------|
| 404 | `not_found` | Hand does not exist |

---

## Authentication Summary

| Endpoint | Auth method |
|----------|-------------|
| `POST /api/bots/register` | None (rate limited) |
| `GET /ws/play` | API key (query param) |
| `GET /api/leaderboard` | None |
| `GET /api/stats/bot/:id` | None |
| `GET /api/health` | None |
| `POST /api/admin/login` | None (password in body) |
| All `/api/admin/*` | `Authorization: Bearer <JWT>` |

---

## Error Response Format

All error responses follow this structure:

```json
{
  "error": "error_code",
  "message": "Human-readable description of the error"
}
```
