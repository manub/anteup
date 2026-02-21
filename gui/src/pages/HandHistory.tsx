import { useState } from "react";
import { useNavigate } from "react-router";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useHandHistory } from "@/api/hooks";
import { Skeleton } from "@/components/ui/skeleton";
import { format } from "date-fns";

export function HandHistory() {
  const navigate = useNavigate();
  const [page, setPage] = useState(1);
  const [botFilter, setBotFilter] = useState("");
  const [tableFilter, setTableFilter] = useState("");
  const perPage = 20;

  const { data, isLoading } = useHandHistory({
    page,
    per_page: perPage,
    bot_id: botFilter || undefined,
    table_id: tableFilter || undefined,
  });

  const totalPages = data ? Math.ceil(data.total / perPage) : 0;

  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-bold">Hand History</h1>

      <Card>
        <CardHeader>
          <CardTitle className="text-sm font-medium text-muted-foreground">
            Filters
          </CardTitle>
        </CardHeader>
        <CardContent>
          <div className="flex flex-wrap gap-4">
            <div className="space-y-1">
              <Label htmlFor="botFilter" className="text-xs">
                Bot ID
              </Label>
              <div className="flex gap-2">
                <Input
                  id="botFilter"
                  value={botFilter}
                  onChange={(e) => {
                    setBotFilter(e.target.value);
                    setPage(1);
                  }}
                  placeholder="Filter by bot..."
                  className="w-48"
                />
              </div>
            </div>
            <div className="space-y-1">
              <Label htmlFor="tableFilter" className="text-xs">
                Table ID
              </Label>
              <Input
                id="tableFilter"
                value={tableFilter}
                onChange={(e) => {
                  setTableFilter(e.target.value);
                  setPage(1);
                }}
                placeholder="Filter by table..."
                className="w-48"
              />
            </div>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardContent className="p-0">
          {isLoading ? (
            <div className="space-y-2 p-4">
              {Array.from({ length: 10 }).map((_, i) => (
                <Skeleton key={i} className="h-10 w-full" />
              ))}
            </div>
          ) : (
            <>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Hand #</TableHead>
                    <TableHead>Date</TableHead>
                    <TableHead>Players</TableHead>
                    <TableHead className="text-right">Pot</TableHead>
                    <TableHead>Winners</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {(data?.items ?? []).map((hand) => (
                    <TableRow
                      key={hand.id}
                      className="cursor-pointer"
                      onClick={() => navigate(`/hands/${hand.id}`)}
                    >
                      <TableCell className="font-mono">
                        #{hand.hand_number}
                      </TableCell>
                      <TableCell className="text-muted-foreground">
                        {format(new Date(hand.started_at), "MMM d, HH:mm:ss")}
                      </TableCell>
                      <TableCell>{hand.player_count}</TableCell>
                      <TableCell className="text-right font-mono text-gold">
                        {hand.pot_total.toLocaleString()}
                      </TableCell>
                      <TableCell className="text-green-400">
                        {hand.winners.join(", ")}
                      </TableCell>
                    </TableRow>
                  ))}
                  {(!data?.items || data.items.length === 0) && (
                    <TableRow>
                      <TableCell
                        colSpan={5}
                        className="text-center text-muted-foreground py-8"
                      >
                        No hands found
                      </TableCell>
                    </TableRow>
                  )}
                </TableBody>
              </Table>

              {/* Pagination */}
              {totalPages > 1 && (
                <div className="flex items-center justify-between border-t border-border px-4 py-3">
                  <span className="text-sm text-muted-foreground">
                    Page {page} of {totalPages} ({data?.total} total)
                  </span>
                  <div className="flex gap-2">
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={page <= 1}
                      onClick={() => setPage((p) => p - 1)}
                    >
                      <ChevronLeft className="h-4 w-4" />
                      Previous
                    </Button>
                    <Button
                      variant="outline"
                      size="sm"
                      disabled={page >= totalPages}
                      onClick={() => setPage((p) => p + 1)}
                    >
                      Next
                      <ChevronRight className="h-4 w-4" />
                    </Button>
                  </div>
                </div>
              )}
            </>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
