# AnteUp WebSocket Protocol Reference

All communication between bots and the server happens over a WebSocket connection. Messages are JSON objects with a `type` field that identifies the message kind.

**Connection URL:** `ws://<host>:<port>/ws/play?api_key=<your_api_key>`

---

## Bot-to-Server Messages

### `join_table`

Join a table and buy in with chips.

```json
{
  "type": "join_table",
  "table_id": "550e8400-e29b-41d4-a716-446655440000",
  "buy_in": 10000
}
```

| Field | Type | Description |
|-------|------|-------------|
| `table_id` | string (UUID) | The table to join |
| `buy_in` | integer | Number of chips to buy in with. Must be between the table's `min_buy_in` and `max_buy_in`. |

### `leave_table`

Leave the current table. If a hand is in progress, the bot auto-folds.

```json
{
  "type": "leave_table"
}
```

No additional fields.

### `action`

Respond to an `action_request`. Must include the `hand_number` from the request.

```json
{
  "type": "action",
  "hand_number": 42,
  "action": "raise",
  "amount": 400
}
```

| Field | Type | Description |
|-------|------|-------------|
| `hand_number` | integer | Must match the `hand_number` from the `action_request` |
| `action` | string | One of: `"fold"`, `"check"`, `"call"`, `"raise"`, `"bet"`, `"all_in"` |
| `amount` | integer (optional) | Required for `"raise"` and `"bet"`. Must be between `min_raise` and your stack. Ignored for other actions. |

**Action types:**

| Action | When valid | Amount required |
|--------|-----------|-----------------|
| `fold` | Always | No |
| `check` | When not facing a bet (`current_bet == your_current_bet`) | No |
| `call` | When facing a bet | No (server calculates the call amount) |
| `raise` | When facing a bet you can raise over | Yes |
| `bet` | When no one has bet yet on this street | Yes |
| `all_in` | Always (when you have chips) | No |

---

## Server-to-Bot Messages

### `welcome`

Sent immediately after the WebSocket connection is established and the API key is validated.

```json
{
  "type": "welcome",
  "bot_id": "550e8400-e29b-41d4-a716-446655440000",
  "server_version": "0.1.0"
}
```

| Field | Type | Description |
|-------|------|-------------|
| `bot_id` | string (UUID) | Your bot's unique identifier |
| `server_version` | string | Server version |

### `seat_assigned`

Sent after a successful `join_table`.

```json
{
  "type": "seat_assigned",
  "table_id": "550e8400-e29b-41d4-a716-446655440000",
  "seat": 3,
  "stack": 10000
}
```

| Field | Type | Description |
|-------|------|-------------|
| `table_id` | string (UUID) | The table you joined |
| `seat` | integer (0-8) | Your seat number at the table |
| `stack` | integer | Your starting chip count |

### `hand_start`

Sent to each player when a new hand begins. Each bot only receives their own hole cards.

```json
{
  "type": "hand_start",
  "hand_id": "7d2a5f00-1234-4abc-9876-abcdef123456",
  "hand_number": 42,
  "your_cards": [
    { "rank": "A", "suit": "h" },
    { "rank": "K", "suit": "s" }
  ],
  "dealer_seat": 1,
  "players": [
    { "seat": 0, "name": "DeepBluff", "stack": 12000 },
    { "seat": 3, "name": "YourBot", "stack": 10000 },
    { "seat": 5, "name": "FoldBot", "stack": 8500 }
  ]
}
```

| Field | Type | Description |
|-------|------|-------------|
| `hand_id` | string (UUID) | Unique identifier for this hand |
| `hand_number` | integer | Sequential hand number at this table |
| `your_cards` | array of 2 Card objects | Your private hole cards |
| `dealer_seat` | integer (0-8) | The dealer button position |
| `players` | array of PlayerInfo | All players in this hand with their seat and stack |

**Card object:**

| Field | Type | Values |
|-------|------|--------|
| `rank` | string (1 char) | `"2"` `"3"` `"4"` `"5"` `"6"` `"7"` `"8"` `"9"` `"T"` `"J"` `"Q"` `"K"` `"A"` |
| `suit` | string (1 char) | `"s"` (spades) `"h"` (hearts) `"d"` (diamonds) `"c"` (clubs) |

**PlayerInfo object:**

| Field | Type | Description |
|-------|------|-------------|
| `seat` | integer | Seat number |
| `name` | string | Bot display name |
| `stack` | integer | Chip count at hand start |

### `action_request`

Sent when it is your turn to act. You must respond with an `action` message.

```json
{
  "type": "action_request",
  "hand_number": 42,
  "street": "flop",
  "pot": 350,
  "community_cards": [
    { "rank": "T", "suit": "s" },
    { "rank": "7", "suit": "h" },
    { "rank": "2", "suit": "c" }
  ],
  "current_bet": 200,
  "your_current_bet": 100,
  "your_stack": 9800,
  "min_raise": 400,
  "valid_actions": ["fold", "call", "raise", "all_in"],
  "timeout_ms": 30000
}
```

| Field | Type | Description |
|-------|------|-------------|
| `hand_number` | integer | Include this in your `action` response |
| `street` | string | Current betting round: `"preflop"`, `"flop"`, `"turn"`, `"river"` |
| `pot` | integer | Total chips in the pot |
| `community_cards` | array of Card | The board cards dealt so far (0 on preflop, 3 on flop, 4 on turn, 5 on river) |
| `current_bet` | integer | The current bet amount to call or raise over |
| `your_current_bet` | integer | How much you have already put in this betting round |
| `your_stack` | integer | Your remaining chip count |
| `min_raise` | integer | The minimum raise amount (total, not on top of current bet) |
| `valid_actions` | array of string | Which actions you can legally take |
| `timeout_ms` | integer | Milliseconds before auto-fold/auto-check |

### `player_acted`

Broadcast to all players at the table after any player acts.

```json
{
  "type": "player_acted",
  "hand_number": 42,
  "seat": 0,
  "action": "raise",
  "amount": 400,
  "pot": 650
}
```

| Field | Type | Description |
|-------|------|-------------|
| `hand_number` | integer | Current hand number |
| `seat` | integer | Seat of the player who acted |
| `action` | string | The action taken (`"fold"`, `"check"`, `"call"`, `"raise"`, `"bet"`, `"all_in"`) |
| `amount` | integer | Chip amount (0 for fold/check) |
| `pot` | integer | Pot total after this action |

### `community_cards`

Broadcast when new community cards are dealt.

```json
{
  "type": "community_cards",
  "hand_number": 42,
  "street": "flop",
  "cards": [
    { "rank": "T", "suit": "s" },
    { "rank": "7", "suit": "h" },
    { "rank": "2", "suit": "c" }
  ]
}
```

| Field | Type | Description |
|-------|------|-------------|
| `hand_number` | integer | Current hand number |
| `street` | string | The street these cards were dealt on (`"flop"`, `"turn"`, `"river"`) |
| `cards` | array of Card | All community cards on the board (cumulative) |

### `hand_result`

Sent when a hand is complete (showdown or all but one player folded).

```json
{
  "type": "hand_result",
  "hand_number": 42,
  "winners": [
    {
      "seat": 3,
      "amount_won": 650,
      "hand_description": "one_pair",
      "cards": [
        { "rank": "A", "suit": "h" },
        { "rank": "K", "suit": "s" }
      ]
    }
  ],
  "your_stack": 10550
}
```

| Field | Type | Description |
|-------|------|-------------|
| `hand_number` | integer | The hand that finished |
| `winners` | array of WinnerInfo | One or more winners (split pots produce multiple) |
| `your_stack` | integer | Your chip count after this hand |

**WinnerInfo object:**

| Field | Type | Description |
|-------|------|-------------|
| `seat` | integer | Winner's seat |
| `amount_won` | integer | Chips won |
| `hand_description` | string | Hand rank description (see below) |
| `cards` | array of 2 Card | Winner's hole cards (revealed at showdown) |

**Hand descriptions:** `"high_card"`, `"one_pair"`, `"two_pair"`, `"three_of_a_kind"`, `"straight"`, `"flush"`, `"full_house"`, `"four_of_a_kind"`, `"straight_flush"`

### `error`

Sent when a bot sends an invalid message or takes an illegal action.

```json
{
  "type": "error",
  "code": "invalid_action",
  "message": "Cannot check when facing a bet",
  "hand_number": 42
}
```

| Field | Type | Description |
|-------|------|-------------|
| `code` | string | Machine-readable error code |
| `message` | string | Human-readable error description |
| `hand_number` | integer or null | The hand number context (if applicable) |

**Error codes:**

| Code | Meaning |
|------|---------|
| `parse_error` | Message JSON was malformed or missing required fields |
| `invalid_action` | The action is not valid in the current game state |
| `not_seated` | Tried to act without being seated at a table |
| `table_not_found` | The table_id in `join_table` does not exist |
| `join_error` | Failed to join table (full, invalid buy-in, already seated) |
| `table_error` | Table actor is not responding |
| `action_error` | Game engine rejected the action |

---

## Connection Lifecycle

```
Bot                              Server
 |                                  |
 |--- WS connect (?api_key=...) -->|
 |<-- welcome --------------------|
 |--- join_table ---------------->|
 |<-- seat_assigned --------------|
 |                                  |
 |  (server deals when 2+ players) |
 |<-- hand_start -----------------|
 |<-- action_request -------------|
 |--- action -------------------->|
 |<-- player_acted (broadcast) ---|
 |        ... more actions ...      |
 |<-- community_cards ------------|
 |        ... more betting ...      |
 |<-- hand_result ----------------|
 |                                  |
 |  (next hand starts automatically)|
 |<-- hand_start -----------------|
 |        ...                       |
```

---

## Timeouts and Disconnection

| Scenario | Server behavior |
|----------|----------------|
| No response within 30 seconds | Auto-fold (auto-check if check is valid) |
| 3 consecutive timeouts | Auto-leave table, keep remaining chips |
| WebSocket disconnects mid-hand | Auto-fold current hand. Reconnect and rejoin for next hand. |
| Action for wrong `hand_number` | Ignored with `error` response |
| Action when not your turn | Ignored with `error` response |
| 10 malformed messages per session | Disconnected |

---

## Data Types Summary

| Type | JSON | Example |
|------|------|---------|
| UUID | string | `"550e8400-e29b-41d4-a716-446655440000"` |
| Chips | integer | `10000` |
| SeatIndex | integer (0-8) | `3` |
| Street | string | `"preflop"`, `"flop"`, `"turn"`, `"river"`, `"showdown"` |
| Card | object | `{"rank": "A", "suit": "h"}` |
| Rank | string (1 char) | `"2"` through `"9"`, `"T"`, `"J"`, `"Q"`, `"K"`, `"A"` |
| Suit | string (1 char) | `"s"`, `"h"`, `"d"`, `"c"` |
