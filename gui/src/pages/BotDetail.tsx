import { useParams, useNavigate } from "react-router";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { ArrowLeft, Ban, Trash2 } from "lucide-react";
import { useBotDetail, useDeleteBot, useUpdateBot } from "@/api/hooks";
import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
} from "recharts";
import { formatDistanceToNow } from "date-fns";

export function BotDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { data: bot, isLoading } = useBotDetail(id!);
  const deleteBotMutation = useDeleteBot();
  const updateBotMutation = useUpdateBot();

  if (isLoading) {
    return (
      <div className="space-y-6">
        <Skeleton className="h-8 w-48" />
        <div className="grid gap-4 md:grid-cols-3">
          {Array.from({ length: 3 }).map((_, i) => (
            <Skeleton key={i} className="h-28" />
          ))}
        </div>
      </div>
    );
  }

  if (!bot) {
    return (
      <div className="text-center text-muted-foreground py-12">
        Bot not found
      </div>
    );
  }

  // Mock profit history for chart until backend provides it
  const profitHistory = Array.from({ length: 20 }, (_, i) => ({
    hand: i + 1,
    profit: Math.round((Math.random() - 0.45) * 1000),
  }));

  let runningTotal = 0;
  const cumulativeProfit = profitHistory.map((p) => {
    runningTotal += p.profit;
    return { hand: p.hand, profit: runningTotal };
  });

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <Button variant="ghost" size="icon" onClick={() => navigate("/bots")}>
          <ArrowLeft className="h-4 w-4" />
        </Button>
        <div className="flex-1">
          <div className="flex items-center gap-3">
            <h1 className="text-2xl font-bold">{bot.name}</h1>
            <Badge
              variant={bot.status === "active" ? "default" : "destructive"}
            >
              {bot.status}
            </Badge>
          </div>
          <p className="text-sm text-muted-foreground">
            Created{" "}
            {formatDistanceToNow(new Date(bot.created_at), {
              addSuffix: true,
            })}
            {bot.last_seen &&
              ` | Last seen ${formatDistanceToNow(new Date(bot.last_seen), {
                addSuffix: true,
              })}`}
          </p>
        </div>
        <div className="flex gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() =>
              updateBotMutation.mutate({
                botId: bot.id,
                data: {
                  status: bot.status === "active" ? "banned" : "active",
                },
              })
            }
          >
            <Ban className="mr-2 h-4 w-4" />
            {bot.status === "active" ? "Ban" : "Unban"}
          </Button>
          <Button
            variant="destructive"
            size="sm"
            onClick={() => {
              deleteBotMutation.mutate(bot.id);
              navigate("/bots");
            }}
          >
            <Trash2 className="mr-2 h-4 w-4" />
            Revoke Key
          </Button>
        </div>
      </div>

      <div className="grid gap-4 md:grid-cols-3">
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium text-muted-foreground">
              Hands Played
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">
              {bot.stats.hands_played.toLocaleString()}
            </div>
          </CardContent>
        </Card>
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium text-muted-foreground">
              Total Profit
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div
              className={`text-2xl font-bold font-mono ${
                bot.stats.total_profit >= 0
                  ? "text-green-400"
                  : "text-red-400"
              }`}
            >
              {bot.stats.total_profit >= 0 ? "+" : ""}
              {bot.stats.total_profit.toLocaleString()}
            </div>
          </CardContent>
        </Card>
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium text-muted-foreground">
              Biggest Pot Won
            </CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-gold">
              {bot.stats.biggest_pot.toLocaleString()}
            </div>
          </CardContent>
        </Card>
      </div>

      <Card>
        <CardHeader>
          <CardTitle className="text-lg">Profit Over Time</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <LineChart data={cumulativeProfit}>
                <CartesianGrid
                  strokeDasharray="3 3"
                  stroke="hsl(var(--border))"
                />
                <XAxis
                  dataKey="hand"
                  stroke="hsl(var(--muted-foreground))"
                  fontSize={12}
                />
                <YAxis
                  stroke="hsl(var(--muted-foreground))"
                  fontSize={12}
                />
                <Tooltip
                  contentStyle={{
                    backgroundColor: "hsl(var(--card))",
                    border: "1px solid hsl(var(--border))",
                    borderRadius: "var(--radius)",
                  }}
                />
                <Line
                  type="monotone"
                  dataKey="profit"
                  stroke="hsl(var(--gold))"
                  strokeWidth={2}
                  dot={false}
                />
              </LineChart>
            </ResponsiveContainer>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
