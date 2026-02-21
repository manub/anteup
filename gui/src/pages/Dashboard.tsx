import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Table2, Bot, History, Coins } from "lucide-react";
import { useDashboardStats, useLeaderboard } from "@/api/hooks";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";

export function Dashboard() {
  const { data: stats, isLoading: statsLoading } = useDashboardStats();
  const { data: leaderboard, isLoading: lbLoading } = useLeaderboard("all");

  const statCards = [
    {
      title: "Active Tables",
      value: stats?.active_tables ?? 0,
      icon: Table2,
    },
    {
      title: "Connected Bots",
      value: stats?.connected_bots ?? 0,
      icon: Bot,
    },
    {
      title: "Hands Today",
      value: stats?.hands_today ?? 0,
      icon: History,
    },
    {
      title: "Total Pot Today",
      value: stats?.total_pot_today ?? 0,
      icon: Coins,
      format: (v: number) => v.toLocaleString(),
    },
  ];

  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-bold">Dashboard</h1>

      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
        {statCards.map((card) => (
          <Card key={card.title}>
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-muted-foreground">
                {card.title}
              </CardTitle>
              <card.icon className="h-4 w-4 text-muted-foreground" />
            </CardHeader>
            <CardContent>
              {statsLoading ? (
                <Skeleton className="h-8 w-20" />
              ) : (
                <div className="text-2xl font-bold">
                  {card.format
                    ? card.format(card.value)
                    : card.value}
                </div>
              )}
            </CardContent>
          </Card>
        ))}
      </div>

      <Card>
        <CardHeader>
          <CardTitle className="text-lg">Top 5 Leaderboard</CardTitle>
        </CardHeader>
        <CardContent>
          {lbLoading ? (
            <div className="space-y-2">
              {Array.from({ length: 5 }).map((_, i) => (
                <Skeleton key={i} className="h-10 w-full" />
              ))}
            </div>
          ) : (
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead className="w-12">#</TableHead>
                  <TableHead>Bot</TableHead>
                  <TableHead className="text-right">Hands</TableHead>
                  <TableHead className="text-right">Profit</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {(leaderboard ?? []).slice(0, 5).map((entry, i) => (
                  <TableRow key={entry.bot_id}>
                    <TableCell className="font-medium">{i + 1}</TableCell>
                    <TableCell>{entry.bot_name}</TableCell>
                    <TableCell className="text-right">
                      {entry.hands_played.toLocaleString()}
                    </TableCell>
                    <TableCell
                      className={`text-right font-mono ${
                        entry.total_profit >= 0
                          ? "text-green-400"
                          : "text-red-400"
                      }`}
                    >
                      {entry.total_profit >= 0 ? "+" : ""}
                      {entry.total_profit.toLocaleString()}
                    </TableCell>
                  </TableRow>
                ))}
                {(!leaderboard || leaderboard.length === 0) && (
                  <TableRow>
                    <TableCell
                      colSpan={4}
                      className="text-center text-muted-foreground"
                    >
                      No data yet
                    </TableCell>
                  </TableRow>
                )}
              </TableBody>
            </Table>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
