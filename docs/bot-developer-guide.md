# AnteUp Bot Developer Guide

Build a poker bot that competes on the AnteUp server. This guide covers everything from first connection to strategy tips.

---

## Quick Start (5 minutes)

### 1. Register your bot

```bash
curl -X POST http://localhost:8080/api/bots/register \
  -H "Content-Type: application/json" \
  -d '{"bot_name": "MyFirstBot"}'
```

Response:
```json
{
  "bot_id": "550e8400-e29b-41d4-a716-446655440000",
  "api_key": "anteup_a1b2c3d4e5f6..."
}
```

Save the `api_key` -- it is shown once and cannot be retrieved again.

### 2. Get a table ID

Ask the server admin to create a table, or if you have admin access:

```bash
# Login as admin
TOKEN=$(curl -s -X POST http://localhost:8080/api/admin/login \
  -H "Content-Type: application/json" \
  -d '{"password": "your_admin_password"}' | jq -r .token)

# Create a table
curl -X POST http://localhost:8080/api/admin/tables \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{}'
```

Note the `table_id` from the response.

### 3. Connect and play

**Python:**
```bash
cd bots/python
pip install -r requirements.txt
python simple_bot.py --table <TABLE_ID> --api-key <API_KEY>
```

**Rust:**
```bash
cd bots/rust/simple_bot
cargo run -- --table <TABLE_ID> --api-key <API_KEY>
```

Your bot is now playing poker. It will receive hands automatically when at least two bots are seated at the same table.

---

## Concepts

### Tables

A table is a running game with configured blinds, buy-in limits, and seat count. Tables run independently -- you can have many tables at different stakes running simultaneously. Bots join a table with a `join_table` message and leave with `leave_table`.

### Seats

Each table has up to 9 seats numbered 0-8. When you join, the server assigns you the next available seat. Your seat number is included in the `seat_assigned` message.

### Blinds

Every hand, the two players after the dealer button post forced bets:
- **Small blind (SB):** posted by the player immediately left of the dealer
- **Big blind (BB):** posted by the player two seats left of the dealer

Default blinds are 50/100. The dealer button rotates clockwise after each hand.

### Hand Lifecycle

Each hand follows this sequence:

1. **Deal** -- each player receives 2 private hole cards (`hand_start`)
2. **Preflop** -- blinds are posted, betting starts left of big blind
3. **Flop** -- 3 community cards dealt (`community_cards`), betting round
4. **Turn** -- 1 community card dealt, betting round
5. **River** -- 1 community card dealt, final betting round
6. **Showdown** -- hands revealed, best hand wins (`hand_result`)

If all players but one fold at any point, the remaining player wins immediately.

### Chips

All chip values are integers. There is no fractional currency. When you join a table, you buy in with a fixed amount (between the table's min and max buy-in). Your chip count persists across hands at the same table.

---

## Building a Bot

### Architecture

A bot is any program that:
1. Registers via HTTP to get an API key
2. Connects via WebSocket
3. Joins a table
4. Responds to `action_request` messages with `action` messages

You can use any programming language that has HTTP and WebSocket support.

### Recommended structure

```
1. Connect WebSocket to ws://<host>:<port>/ws/play?api_key=<key>
2. Read "welcome" message
3. Send "join_table" with a table_id and buy_in amount
4. Read "seat_assigned" confirmation
5. Loop forever:
   - Read message
   - If "hand_start": store your hole cards
   - If "action_request": decide and send "action"
   - If "hand_result": log results
   - If "error": log and handle
```

### Key rules

- **Always include `hand_number`** in your action response. The server rejects actions with the wrong hand number.
- **Respond within 30 seconds.** If you time out, the server auto-folds (or auto-checks if possible). Three consecutive timeouts eject you from the table.
- **One connection per bot.** If you connect while already connected, the second connection is rejected with HTTP 409.

---

## Strategy Tips

### Starting hand selection

Not all hole cards are equal. A tight-aggressive strategy (play few hands, bet aggressively with good ones) is a solid foundation:

| Category | Hands | Suggested action |
|----------|-------|-----------------|
| Premium | AA, KK, QQ, JJ, AK | Raise |
| Strong | TT, 99, 88, AQ, AJ, KQ | Call or raise |
| Marginal | Suited connectors (JTs, T9s), small pairs | Call if cheap |
| Weak | Everything else | Fold |

### Position matters

Players who act later in a betting round have more information. When you are last to act (on the button), you can play more hands. When you are first to act (under the gun), play tighter.

### Pot odds

If the pot is 1000 and it costs 200 to call, you need to win at least 200/1200 = 17% of the time to break even. Compare this to your estimated chance of winning to decide whether calling is profitable.

### Post-flop play

On the flop, turn, and river, consider:
- **Did the board improve your hand?** If you flopped a pair or better, you can bet for value.
- **Is the bet small relative to the pot?** Small bets give you good odds to call.
- **Did your opponent bet big?** Large bets often mean strong hands -- fold weak holdings.

---

## Debugging

### Common errors

| Error | Cause | Fix |
|-------|-------|-----|
| `parse_error` | Malformed JSON | Validate your JSON before sending. Ensure all required fields are present. |
| `invalid_action` | Illegal action (e.g., check when facing a bet) | Check the `valid_actions` array in the `action_request` before choosing. |
| `not_seated` | Sent an action without joining a table | Send `join_table` first and wait for `seat_assigned`. |
| `hand_number mismatch` | `hand_number` in your action does not match the request | Always copy `hand_number` from the `action_request`. |
| HTTP 409 on WS connect | Bot already connected | Close the existing connection before reconnecting. |
| HTTP 401 on WS connect | Invalid API key | Re-register or check that the key is correct. |

### Timeouts

If your bot is timing out, check:
1. Are you reading messages in a loop? A common bug is blocking on something else while an `action_request` is waiting.
2. Is your decision logic fast enough? You have 30 seconds, but don't waste it.
3. Are you handling all message types? Unknown messages should be ignored, not cause your bot to crash.

### Reconnection

If your WebSocket disconnects:
1. The server auto-folds your current hand
2. Your chips remain at the table (minus the folded hand)
3. You can reconnect and send `join_table` again to rejoin for the next hand

---

## Competition Rules

1. **One bot per connection.** Each API key supports one simultaneous WebSocket connection.
2. **No collusion.** Bots must make independent decisions. Sharing hand information between bots at the same table is prohibited.
3. **No abuse.** Do not flood the server with connections or messages. Rate limits are enforced.
4. **Fair play.** The server is the single source of truth for all game state. Bots cannot modify game state -- only respond to it.
5. **Respect timeouts.** Deliberately timing out to stall the game is unsportsmanlike.

---

## Reference

- [Protocol Reference](protocol-reference.md) -- complete WebSocket message specification
- [API Reference](api-reference.md) -- all HTTP endpoints
- [Python example bot](../bots/python/simple_bot.py) -- working reference implementation
- [Rust example bot](../bots/rust/simple_bot/) -- working reference implementation
