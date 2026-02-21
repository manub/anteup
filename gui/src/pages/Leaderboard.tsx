import { useState } from "react";
import { Card, CardContent } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Trophy } from "lucide-react";
import { useLeaderboard } from "@/api/hooks";
import { Skeleton } from "@/components/ui/skeleton";
import {
  LineChart,
  Line,
  ResponsiveContainer,
} from "recharts";

function Sparkline({ data }: { data: number[] }) {
  if (!data || data.length === 0) return null;

  const chartData = data.map((v, i) => ({ i, v }));
  const isPositive = data[data.length - 1] >= (data[0] ?? 0);

  return (
    <div className="w-20 h-8">
      <ResponsiveContainer width="100%" height="100%">
        <LineChart data={chartData}>
          <Line
            type="monotone"
            dataKey="v"
            stroke={isPositive ? "#4ade80" : "#f87171"}
            strokeWidth={1.5}
            dot={false}
          />
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}

function RankBadge({ rank }: { rank: number }) {
  if (rank === 1)
    return (
      <Badge className="bg-yellow-500/20 text-yellow-400 border-yellow-500/30">
        <Trophy className="mr-1 h-3 w-3" />1st
      </Badge>
    );
  if (rank === 2)
    return (
      <Badge className="bg-gray-400/20 text-gray-300 border-gray-400/30">
        2nd
      </Badge>
    );
  if (rank === 3)
    return (
      <Badge className="bg-orange-500/20 text-orange-400 border-orange-500/30">
        3rd
      </Badge>
    );
  return <span className="text-muted-foreground">{rank}</span>;
}

export function Leaderboard() {
  const [period, setPeriod] = useState("all");
  const { data: leaderboard, isLoading } = useLeaderboard(period);

  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-bold">Leaderboard</h1>

      <Tabs value={period} onValueChange={setPeriod}>
        <TabsList>
          <TabsTrigger value="all">All Time</TabsTrigger>
          <TabsTrigger value="today">Today</TabsTrigger>
          <TabsTrigger value="week">This Week</TabsTrigger>
          <TabsTrigger value="month">This Month</TabsTrigger>
        </TabsList>

        <TabsContent value={period}>
          <Card>
            <CardContent className="p-0">
              {isLoading ? (
                <div className="space-y-2 p-4">
                  {Array.from({ length: 10 }).map((_, i) => (
                    <Skeleton key={i} className="h-12 w-full" />
                  ))}
                </div>
              ) : (
                <Table>
                  <TableHeader>
                    <TableRow>
                      <TableHead className="w-16">Rank</TableHead>
                      <TableHead>Bot</TableHead>
                      <TableHead className="text-right">Hands</TableHead>
                      <TableHead className="text-right">Biggest Pot</TableHead>
                      <TableHead className="w-24">Trend</TableHead>
                      <TableHead className="text-right">Profit</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {(leaderboard ?? []).map((entry, i) => (
                      <TableRow key={entry.bot_id}>
                        <TableCell>
                          <RankBadge rank={i + 1} />
                        </TableCell>
                        <TableCell className="font-medium">
                          {entry.bot_name}
                        </TableCell>
                        <TableCell className="text-right text-muted-foreground">
                          {entry.hands_played.toLocaleString()}
                        </TableCell>
                        <TableCell className="text-right font-mono text-gold">
                          {entry.biggest_pot.toLocaleString()}
                        </TableCell>
                        <TableCell>
                          <Sparkline
                            data={entry.profit_history ?? []}
                          />
                        </TableCell>
                        <TableCell
                          className={`text-right font-mono font-medium ${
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
                          colSpan={6}
                          className="text-center text-muted-foreground py-8"
                        >
                          No data for this period
                        </TableCell>
                      </TableRow>
                    )}
                  </TableBody>
                </Table>
              )}
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  );
}
