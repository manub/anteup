import { useParams, useNavigate } from "react-router";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { ScrollArea } from "@/components/ui/scroll-area";
import { ArrowLeft, Trash2, Radio } from "lucide-react";
import { useTableDetail, useDeleteTable } from "@/api/hooks";
import { useTableWebSocket } from "@/hooks/useWebSocket";
import { TableView } from "@/components/table/TableView";
import type { LiveTableState } from "@/api/types";

export function TableDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { data: table, isLoading } = useTableDetail(id!);
  const deleteTableMutation = useDeleteTable();
  const liveState = useTableWebSocket(id);

  if (isLoading) {
    return (
      <div className="space-y-6">
        <Skeleton className="h-8 w-48" />
        <Skeleton className="h-96" />
      </div>
    );
  }

  if (!table) {
    return (
      <div className="text-center text-muted-foreground py-12">
        Table not found
      </div>
    );
  }

  // Build live state from either WebSocket or REST polling
  const displayState: LiveTableState = liveState ?? {
    table_id: table.id,
    table_name: table.name,
    status: table.status,
    hand_number: table.hand_number,
    pot: 0,
    community_cards: [],
    street: "waiting",
    players: table.players.map((p) => ({
      seat: p.seat,
      bot_id: p.bot_id,
      bot_name: p.bot_name,
      stack: p.stack,
      current_bet: 0,
      is_folded: false,
      is_all_in: false,
    })),
    actions: [],
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <Button
          variant="ghost"
          size="icon"
          onClick={() => navigate("/tables")}
        >
          <ArrowLeft className="h-4 w-4" />
        </Button>
        <div className="flex-1">
          <div className="flex items-center gap-3">
            <h1 className="text-2xl font-bold">{table.name}</h1>
            <Badge
              variant={
                table.status === "playing" ? "default" : "secondary"
              }
            >
              {table.status}
            </Badge>
            {liveState && (
              <Badge variant="outline" className="text-green-400 border-green-400/30">
                <Radio className="mr-1 h-3 w-3 animate-pulse" />
                Live
              </Badge>
            )}
          </div>
          <p className="text-sm text-muted-foreground">
            Blinds {table.config.small_blind}/{table.config.big_blind} | Buy-in{" "}
            {table.config.min_buy_in.toLocaleString()}-
            {table.config.max_buy_in.toLocaleString()} | Max{" "}
            {table.config.max_players} players
          </p>
        </div>
        <Button
          variant="destructive"
          size="sm"
          onClick={() => {
            deleteTableMutation.mutate(table.id);
            navigate("/tables");
          }}
        >
          <Trash2 className="mr-2 h-4 w-4" />
          Shut Down
        </Button>
      </div>

      {/* Live Table View */}
      <Card>
        <CardContent className="p-4">
          <TableView state={displayState} />
        </CardContent>
      </Card>

      {/* Action Feed */}
      <Card>
        <CardHeader>
          <CardTitle className="text-lg">Action Feed</CardTitle>
        </CardHeader>
        <CardContent>
          <ScrollArea className="h-48">
            {displayState.actions.length > 0 ? (
              <div className="space-y-1">
                {[...displayState.actions].reverse().map((action, i) => (
                  <div
                    key={i}
                    className="flex items-center gap-2 text-sm py-1 border-b border-border/50 last:border-0"
                  >
                    <span className="font-medium text-gold">
                      {action.bot_name}
                    </span>
                    <Badge variant="outline" className="text-xs">
                      {action.action}
                    </Badge>
                    {action.amount > 0 && (
                      <span className="text-muted-foreground font-mono">
                        {action.amount.toLocaleString()}
                      </span>
                    )}
                    <span className="ml-auto text-xs text-muted-foreground">
                      {action.timestamp}
                    </span>
                  </div>
                ))}
              </div>
            ) : (
              <p className="text-center text-muted-foreground py-4">
                No actions yet
              </p>
            )}
          </ScrollArea>
        </CardContent>
      </Card>
    </div>
  );
}
