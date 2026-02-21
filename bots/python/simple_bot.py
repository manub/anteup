#!/usr/bin/env python3
"""AnteUp simple poker bot -- tight-aggressive preflop strategy.

Usage:
    pip install -r requirements.txt
    python simple_bot.py [--server http://localhost:8080] [--name MyBot]
"""

import argparse
import asyncio
import json
import sys

import httpx
import websockets


# Premium hands: raise 3x big blind
PREMIUM = {
    frozenset("AA"), frozenset("KK"), frozenset("QQ"), frozenset("JJ"),
    frozenset("AKs"), frozenset("AKo"),
}

# Playable hands: call
PLAYABLE_RANKS = {"TT", "99", "88", "AQ", "AJ", "KQ"}

# Cards at rank T or higher
HIGH_RANKS = set("AKQJT")


def hand_key(cards: list[dict]) -> str:
    """Return a short key like 'AA', 'AKs', or 'AKo' from two hole cards."""
    r0, r1 = cards[0]["rank"], cards[1]["rank"]
    s0, s1 = cards[0]["suit"], cards[1]["suit"]
    suited = "s" if s0 == s1 else "o"
    if r0 == r1:
        return r0 + r1
    # Normalize order: higher rank first
    order = "AKQJT98765432"
    if order.index(r0) > order.index(r1):
        r0, r1 = r1, r0
    return r0 + r1 + suited


def classify_hand(cards: list[dict]) -> str:
    """Classify hole cards as 'premium', 'playable', or 'junk'."""
    key = hand_key(cards)
    base = key[:2]  # e.g. "AK" without suited/offsuit marker
    if base in {"AA", "KK", "QQ", "JJ"} or key in {"AKs", "AKo"}:
        return "premium"
    if base in PLAYABLE_RANKS:
        return "playable"
    # Suited connectors with high cards
    if len(key) == 3 and key[2] == "s" and key[0] in HIGH_RANKS and key[1] in HIGH_RANKS:
        return "playable"
    return "junk"


def decide_action(msg: dict, hole_cards: list[dict]) -> dict:
    """Choose an action given an action_request message and our hole cards."""
    valid = msg["valid_actions"]
    hand_number = msg["hand_number"]
    street = msg["street"]

    if street == "preflop":
        tier = classify_hand(hole_cards)
        if tier == "premium":
            if "raise" in valid:
                # Raise 3x the big blind (or min_raise, whichever is larger)
                amount = max(msg["min_raise"], msg["current_bet"] * 3)
                amount = min(amount, msg["your_stack"] + msg["your_current_bet"])
                return {"type": "action", "hand_number": hand_number,
                        "action": "raise", "amount": amount}
            if "call" in valid:
                return {"type": "action", "hand_number": hand_number,
                        "action": "call"}
        elif tier == "playable":
            if "call" in valid:
                # Only call if the bet is not too large (< 10% of stack)
                cost = msg["current_bet"] - msg["your_current_bet"]
                if cost <= msg["your_stack"] * 0.10:
                    return {"type": "action", "hand_number": hand_number,
                            "action": "call"}
            if "check" in valid:
                return {"type": "action", "hand_number": hand_number,
                        "action": "check"}
        # Junk hand or playable too expensive
        if "check" in valid:
            return {"type": "action", "hand_number": hand_number,
                    "action": "check"}
        return {"type": "action", "hand_number": hand_number, "action": "fold"}

    # Post-flop: simplified -- check if free, call small bets, fold large ones
    if "check" in valid:
        return {"type": "action", "hand_number": hand_number, "action": "check"}
    if "call" in valid:
        cost = msg["current_bet"] - msg["your_current_bet"]
        pot = msg["pot"]
        # Call if getting better than 3:1 pot odds
        if pot > 0 and cost <= pot / 3:
            return {"type": "action", "hand_number": hand_number, "action": "call"}
    return {"type": "action", "hand_number": hand_number, "action": "fold"}


async def register(server: str, name: str) -> tuple[str, str]:
    """Register the bot and return (bot_id, api_key)."""
    async with httpx.AsyncClient() as client:
        resp = await client.post(
            f"{server}/api/bots/register",
            json={"bot_name": name},
        )
        resp.raise_for_status()
        data = resp.json()
        return data["bot_id"], data["api_key"]


async def find_table(server: str, api_key: str) -> str | None:
    """Find a joinable table via the admin tables endpoint (if accessible).

    Falls back to None if no tables are listed. The caller should handle this
    by waiting and retrying.
    """
    # The /api/admin/tables endpoint requires admin auth; bots can use
    # /api/tables if available, or the table_id can be passed directly.
    # For now, return None and let the caller supply a table_id.
    return None


async def play(server: str, api_key: str, table_id: str) -> None:
    """Connect via WebSocket and play hands forever."""
    ws_url = server.replace("http://", "ws://").replace("https://", "wss://")
    uri = f"{ws_url}/ws/play?api_key={api_key}"

    hole_cards: list[dict] = []

    async with websockets.connect(uri) as ws:
        # Read welcome
        raw = await ws.recv()
        welcome = json.loads(raw)
        print(f"Connected: {welcome}")

        # Join table
        await ws.send(json.dumps({
            "type": "join_table",
            "table_id": table_id,
            "buy_in": 10000,
        }))

        async for raw_msg in ws:
            msg = json.loads(raw_msg)
            msg_type = msg.get("type")

            if msg_type == "seat_assigned":
                print(f"Seated at {msg['table_id']} seat {msg['seat']} "
                      f"with {msg['stack']} chips")

            elif msg_type == "hand_start":
                hole_cards = msg["your_cards"]
                print(f"Hand #{msg['hand_number']}: "
                      f"{hole_cards[0]['rank']}{hole_cards[0]['suit']} "
                      f"{hole_cards[1]['rank']}{hole_cards[1]['suit']}")

            elif msg_type == "action_request":
                action = decide_action(msg, hole_cards)
                print(f"  -> {action['action']}"
                      + (f" {action.get('amount', '')}" if "amount" in action else ""))
                await ws.send(json.dumps(action))

            elif msg_type == "hand_result":
                for w in msg["winners"]:
                    print(f"  Winner seat {w['seat']}: "
                          f"+{w['amount_won']} ({w['hand_description']})")
                print(f"  My stack: {msg['your_stack']}")

            elif msg_type == "error":
                print(f"  ERROR: [{msg['code']}] {msg['message']}")

            elif msg_type == "player_acted":
                print(f"  Seat {msg['seat']} {msg['action']} {msg['amount']}")

            elif msg_type == "community_cards":
                cards_str = " ".join(
                    f"{c['rank']}{c['suit']}" for c in msg["cards"]
                )
                print(f"  {msg['street']}: {cards_str}")


async def main() -> None:
    parser = argparse.ArgumentParser(description="AnteUp simple poker bot")
    parser.add_argument("--server", default="http://localhost:8080",
                        help="AnteUp server URL")
    parser.add_argument("--name", default="SimpleBot",
                        help="Bot display name")
    parser.add_argument("--table", required=True,
                        help="Table ID to join (UUID)")
    parser.add_argument("--api-key",
                        help="Existing API key (skip registration)")
    args = parser.parse_args()

    if args.api_key:
        api_key = args.api_key
        print(f"Using existing API key")
    else:
        print(f"Registering as '{args.name}'...")
        bot_id, api_key = await register(args.server, args.name)
        print(f"Registered! bot_id={bot_id}")

    print(f"Connecting to table {args.table}...")
    try:
        await play(args.server, api_key, args.table)
    except websockets.ConnectionClosed:
        print("Connection closed by server")
    except KeyboardInterrupt:
        print("\nShutting down")


if __name__ == "__main__":
    asyncio.run(main())
