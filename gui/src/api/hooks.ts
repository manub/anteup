import {
  useQuery,
  useMutation,
  useQueryClient,
} from "@tanstack/react-query";
import { api, setAuthToken } from "./client";
import type {
  Bot,
  BotDetail,
  Table,
  CreateTableRequest,
  LoginRequest,
  LoginResponse,
  DashboardStats,
  LeaderboardEntry,
  HandSummary,
  HandDetail,
  PaginatedResponse,
} from "./types";

// --- Auth ---

export function useLogin() {
  return useMutation({
    mutationFn: async (data: LoginRequest) => {
      const res = await api.post("admin/login", { json: data }).json<LoginResponse>();
      setAuthToken(res.token);
      return res;
    },
  });
}

// --- Dashboard ---

export function useDashboardStats() {
  return useQuery({
    queryKey: ["dashboard"],
    queryFn: () => api.get("admin/dashboard").json<DashboardStats>(),
    refetchInterval: 10_000,
  });
}

// --- Bots ---

export function useBots() {
  return useQuery({
    queryKey: ["bots"],
    queryFn: () => api.get("admin/bots").json<Bot[]>(),
  });
}

export function useBotDetail(botId: string) {
  return useQuery({
    queryKey: ["bots", botId],
    queryFn: () => api.get(`admin/bots/${botId}`).json<BotDetail>(),
    enabled: !!botId,
  });
}

export function useDeleteBot() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (botId: string) => api.delete(`admin/bots/${botId}`).json(),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["bots"] });
    },
  });
}

export function useUpdateBot() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ botId, data }: { botId: string; data: Partial<Bot> }) =>
      api.patch(`admin/bots/${botId}`, { json: data }).json(),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["bots"] });
    },
  });
}

// --- Tables ---

export function useTables() {
  return useQuery({
    queryKey: ["tables"],
    queryFn: () => api.get("admin/tables").json<Table[]>(),
    refetchInterval: 5_000,
  });
}

export function useTableDetail(tableId: string) {
  return useQuery({
    queryKey: ["tables", tableId],
    queryFn: () => api.get(`admin/tables/${tableId}`).json<Table>(),
    enabled: !!tableId,
    refetchInterval: 3_000,
  });
}

export function useCreateTable() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (data: CreateTableRequest) =>
      api.post("admin/tables", { json: data }).json<Table>(),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["tables"] });
    },
  });
}

export function useDeleteTable() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (tableId: string) => api.delete(`admin/tables/${tableId}`).json(),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["tables"] });
    },
  });
}

// --- Hand History ---

export function useHandHistory(params: {
  page?: number;
  per_page?: number;
  bot_id?: string;
  table_id?: string;
}) {
  const searchParams = new URLSearchParams();
  if (params.page) searchParams.set("page", String(params.page));
  if (params.per_page) searchParams.set("per_page", String(params.per_page));
  if (params.bot_id) searchParams.set("bot_id", params.bot_id);
  if (params.table_id) searchParams.set("table_id", params.table_id);

  return useQuery({
    queryKey: ["hands", params],
    queryFn: () =>
      api
        .get("admin/hands", { searchParams })
        .json<PaginatedResponse<HandSummary>>(),
  });
}

export function useHandDetail(handId: string) {
  return useQuery({
    queryKey: ["hands", handId],
    queryFn: () => api.get(`admin/hands/${handId}`).json<HandDetail>(),
    enabled: !!handId,
  });
}

// --- Leaderboard ---

export function useLeaderboard(period: string = "all") {
  return useQuery({
    queryKey: ["leaderboard", period],
    queryFn: () =>
      api
        .get("leaderboard", { searchParams: { period } })
        .json<LeaderboardEntry[]>(),
    refetchInterval: 30_000,
  });
}
