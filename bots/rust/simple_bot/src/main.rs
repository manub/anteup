use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio_tungstenite::{connect_async, tungstenite::Message};

/// AnteUp simple poker bot -- tight-aggressive preflop strategy.
#[derive(Parser)]
struct Args {
    /// AnteUp server URL
    #[arg(long, default_value = "http://localhost:8080")]
    server: String,

    /// Bot display name (used for registration)
    #[arg(long, default_value = "RustBot")]
    name: String,

    /// Table ID to join (UUID)
    #[arg(long)]
    table: String,

    /// Existing API key (skip registration)
    #[arg(long)]
    api_key: Option<String>,
}

// ---- Wire types ----

#[derive(Debug, Deserialize)]
struct RegisterResponse {
    bot_id: String,
    api_key: String,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMsg {
    Welcome { bot_id: String, server_version: String },
    SeatAssigned { table_id: String, seat: u8, stack: u64 },
    HandStart { hand_number: u64, your_cards: Vec<Card>, dealer_seat: u8, players: Vec<serde_json::Value> },
    ActionRequest {
        hand_number: u64, street: String, pot: u64,
        community_cards: Vec<Card>, current_bet: u64, your_current_bet: u64,
        your_stack: u64, min_raise: u64, valid_actions: Vec<String>, timeout_ms: u64,
    },
    PlayerActed { hand_number: u64, seat: u8, action: String, amount: u64, pot: u64 },
    CommunityCards { hand_number: u64, street: String, cards: Vec<Card> },
    HandResult { hand_number: u64, winners: Vec<Winner>, your_stack: u64 },
    Error { code: String, message: String },
}

#[derive(Debug, Clone, Deserialize)]
struct Card {
    rank: char,
    suit: char,
}

#[derive(Debug, Deserialize)]
struct Winner {
    seat: u8,
    amount_won: u64,
    hand_description: String,
}

#[derive(Serialize)]
struct ClientAction {
    r#type: &'static str,
    hand_number: u64,
    action: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<u64>,
}

// ---- Strategy ----

fn classify_hand(cards: &[Card]) -> &'static str {
    let (r0, r1) = (cards[0].rank, cards[1].rank);
    let suited = cards[0].suit == cards[1].suit;
    let pair = r0 == r1;
    let order = "AKQJT98765432";
    let i0 = order.find(r0).unwrap_or(13);
    let i1 = order.find(r1).unwrap_or(13);
    let (hi, lo) = if i0 <= i1 { (r0, r1) } else { (r1, r0) };

    // Premium: AA, KK, QQ, JJ, AK
    if pair && "AKQJ".contains(r0) { return "premium"; }
    if (hi == 'A' && lo == 'K') || (hi == 'K' && lo == 'A') { return "premium"; }

    // Playable: TT-88, AQ, AJ, KQ, suited broadway
    if pair && "T98".contains(r0) { return "playable"; }
    if hi == 'A' && (lo == 'Q' || lo == 'J') { return "playable"; }
    if hi == 'K' && lo == 'Q' { return "playable"; }
    if suited && "AKQJT".contains(hi) && "AKQJT".contains(lo) { return "playable"; }

    "junk"
}

fn decide(msg: &ServerMsg, hole_cards: &[Card]) -> ClientAction {
    if let ServerMsg::ActionRequest {
        hand_number, street, pot, current_bet, your_current_bet,
        your_stack, min_raise, valid_actions, ..
    } = msg {
        let hn = *hand_number;
        let has = |a: &str| valid_actions.iter().any(|v| v == a);

        if street == "preflop" {
            let tier = classify_hand(hole_cards);
            match tier {
                "premium" => {
                    if has("raise") {
                        let amount = (*min_raise).max(current_bet * 3)
                            .min(your_stack + your_current_bet);
                        return ClientAction { r#type: "action", hand_number: hn, action: "raise", amount: Some(amount) };
                    }
                    if has("call") {
                        return ClientAction { r#type: "action", hand_number: hn, action: "call", amount: None };
                    }
                }
                "playable" => {
                    if has("call") {
                        let cost = current_bet.saturating_sub(*your_current_bet);
                        if cost <= your_stack / 10 {
                            return ClientAction { r#type: "action", hand_number: hn, action: "call", amount: None };
                        }
                    }
                    if has("check") {
                        return ClientAction { r#type: "action", hand_number: hn, action: "check", amount: None };
                    }
                }
                _ => {}
            }
            // Junk: check or fold
            if has("check") {
                return ClientAction { r#type: "action", hand_number: hn, action: "check", amount: None };
            }
            return ClientAction { r#type: "action", hand_number: hn, action: "fold", amount: None };
        }

        // Post-flop: check if free, call cheap, else fold
        if has("check") {
            return ClientAction { r#type: "action", hand_number: hn, action: "check", amount: None };
        }
        if has("call") {
            let cost = current_bet.saturating_sub(*your_current_bet);
            if *pot > 0 && cost <= *pot / 3 {
                return ClientAction { r#type: "action", hand_number: hn, action: "call", amount: None };
            }
        }
        return ClientAction { r#type: "action", hand_number: hn, action: "fold", amount: None };
    }
    unreachable!("decide() called with non-ActionRequest");
}

// ---- Main ----

async fn register(server: &str, name: &str) -> anyhow::Result<(String, String)> {
    let client = reqwest::Client::new();
    let resp: RegisterResponse = client
        .post(format!("{server}/api/bots/register"))
        .json(&serde_json::json!({ "bot_name": name }))
        .send().await?
        .error_for_status()?
        .json().await?;
    Ok((resp.bot_id, resp.api_key))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let api_key = match args.api_key {
        Some(key) => {
            println!("Using existing API key");
            key
        }
        None => {
            println!("Registering as '{}'...", args.name);
            let (bot_id, key) = register(&args.server, &args.name).await?;
            println!("Registered! bot_id={bot_id}");
            key
        }
    };

    let ws_url = args.server.replace("http://", "ws://").replace("https://", "wss://");
    let uri = format!("{ws_url}/ws/play?api_key={api_key}");
    println!("Connecting to {uri}...");

    let (ws_stream, _) = connect_async(&uri).await?;
    let (mut sink, mut stream) = ws_stream.split();

    let mut hole_cards: Vec<Card> = Vec::new();

    // Read welcome
    if let Some(Ok(Message::Text(raw))) = stream.next().await {
        let msg: ServerMsg = serde_json::from_str(&raw)?;
        if let ServerMsg::Welcome { bot_id, server_version } = &msg {
            println!("Connected: bot_id={bot_id} server={server_version}");
        }
    }

    // Join table
    let join = serde_json::json!({
        "type": "join_table",
        "table_id": args.table,
        "buy_in": 10000,
    });
    sink.send(Message::Text(join.to_string().into())).await?;

    while let Some(raw) = stream.next().await {
        let raw = match raw {
            Ok(Message::Text(t)) => t,
            Ok(Message::Close(_)) => break,
            Ok(_) => continue,
            Err(e) => { eprintln!("WS error: {e}"); break; }
        };

        let msg: ServerMsg = match serde_json::from_str(&raw) {
            Ok(m) => m,
            Err(e) => { eprintln!("Parse error: {e} raw={raw}"); continue; }
        };

        match &msg {
            ServerMsg::SeatAssigned { table_id, seat, stack } => {
                println!("Seated at {table_id} seat {seat} with {stack} chips");
            }
            ServerMsg::HandStart { hand_number, your_cards, .. } => {
                hole_cards = your_cards.clone();
                let c = &hole_cards;
                println!("Hand #{hand_number}: {}{} {}{}",
                    c[0].rank, c[0].suit, c[1].rank, c[1].suit);
            }
            ServerMsg::ActionRequest { .. } => {
                let action = decide(&msg, &hole_cards);
                let action_name = action.action;
                let amount_str = action.amount.map(|a| format!(" {a}")).unwrap_or_default();
                println!("  -> {action_name}{amount_str}");
                let json = serde_json::to_string(&action)?;
                sink.send(Message::Text(json.into())).await?;
            }
            ServerMsg::PlayerActed { seat, action, amount, .. } => {
                println!("  Seat {seat} {action} {amount}");
            }
            ServerMsg::CommunityCards { street, cards, .. } => {
                let s: Vec<String> = cards.iter().map(|c| format!("{}{}", c.rank, c.suit)).collect();
                println!("  {street}: {}", s.join(" "));
            }
            ServerMsg::HandResult { winners, your_stack, .. } => {
                for w in winners {
                    println!("  Winner seat {}: +{} ({})", w.seat, w.amount_won, w.hand_description);
                }
                println!("  My stack: {your_stack}");
            }
            ServerMsg::Error { code, message, .. } => {
                eprintln!("  ERROR: [{code}] {message}");
            }
            _ => {}
        }
    }

    println!("Disconnected");
    Ok(())
}
