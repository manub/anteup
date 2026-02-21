// Types mirroring the Rust server protocol

export interface Bot {
  id: string;
  name: string;
  status: "active" | "banned";
  created_at: string;
  last_seen: string | null;
}

export interface BotStats {
  bot_id: string;
  hands_played: number;
  total_profit: number;
  biggest_pot: number;
  updated_at: string;
}

export interface BotDetail extends Bot {
  stats: BotStats;
}

export interface Table {
  id: string;
  name: string;
  config: TableConfig;
  status: "waiting" | "playing" | "paused";
  players: TablePlayer[];
  hand_number: number;
}

export interface TableConfig {
  small_blind: number;
  big_blind: number;
  min_buy_in: number;
  max_buy_in: number;
  max_players: number;
  action_timeout_ms: number;
}

export interface TablePlayer {
  seat: number;
  bot_id: string;
  bot_name: string;
  stack: number;
}

export interface CreateTableRequest {
  name: string;
  small_blind: number;
  big_blind: number;
  min_buy_in: number;
  max_buy_in: number;
  max_players: number;
}

export interface LoginRequest {
  password: string;
}

export interface LoginResponse {
  token: string;
}

export interface DashboardStats {
  active_tables: number;
  connected_bots: number;
  hands_today: number;
  total_pot_today: number;
}

export interface LeaderboardEntry {
  bot_id: string;
  bot_name: string;
  hands_played: number;
  total_profit: number;
  biggest_pot: number;
  profit_history?: number[];
}

export interface CardDto {
  rank: string;
  suit: string;
}

export interface HandSummary {
  id: string;
  table_id: string;
  hand_number: number;
  started_at: string;
  ended_at: string;
  pot_total: number;
  player_count: number;
  winners: string[];
}

export interface HandAction {
  seat: number;
  bot_name: string;
  action: string;
  amount: number;
  street: string;
}

export interface HandPlayer {
  bot_id: string;
  bot_name: string;
  seat: number;
  hole_cards: CardDto[] | null;
  chip_delta: number;
}

export interface HandDetail {
  id: string;
  table_id: string;
  hand_number: number;
  started_at: string;
  ended_at: string;
  community_cards: CardDto[];
  pot_total: number;
  players: HandPlayer[];
  actions: HandAction[];
}

export interface PaginatedResponse<T> {
  items: T[];
  total: number;
  page: number;
  per_page: number;
}

// WebSocket admin feed messages
export interface AdminFeedMessage {
  type: string;
  table_id?: string;
  data?: unknown;
}

export interface LiveTableState {
  table_id: string;
  table_name: string;
  status: "waiting" | "playing" | "paused";
  hand_number: number;
  pot: number;
  community_cards: CardDto[];
  street: string;
  players: LiveSeatState[];
  current_actor?: number;
  actions: LiveAction[];
}

export interface LiveSeatState {
  seat: number;
  bot_id: string;
  bot_name: string;
  stack: number;
  hole_cards?: CardDto[];
  current_bet: number;
  is_folded: boolean;
  is_all_in: boolean;
}

export interface LiveAction {
  seat: number;
  bot_name: string;
  action: string;
  amount: number;
  timestamp: string;
}
