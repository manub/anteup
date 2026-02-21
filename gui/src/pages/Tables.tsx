import { useState } from "react";
import { useNavigate } from "react-router";
import { Card, CardContent } from "@/components/ui/card";
import { Badge } from "@/components/ui/badge";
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
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog";
import { Plus, Trash2 } from "lucide-react";
import { useTables, useCreateTable, useDeleteTable } from "@/api/hooks";
import { Skeleton } from "@/components/ui/skeleton";
import type { CreateTableRequest } from "@/api/types";

const defaultForm: CreateTableRequest = {
  name: "",
  small_blind: 50,
  big_blind: 100,
  min_buy_in: 2000,
  max_buy_in: 20000,
  max_players: 9,
};

export function Tables() {
  const navigate = useNavigate();
  const { data: tables, isLoading } = useTables();
  const createTableMutation = useCreateTable();
  const deleteTableMutation = useDeleteTable();
  const [dialogOpen, setDialogOpen] = useState(false);
  const [form, setForm] = useState(defaultForm);

  const handleCreate = async () => {
    await createTableMutation.mutateAsync(form);
    setForm(defaultForm);
    setDialogOpen(false);
  };

  const statusColor = (status: string) => {
    switch (status) {
      case "playing":
        return "default";
      case "waiting":
        return "secondary";
      case "paused":
        return "outline";
      default:
        return "secondary" as const;
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-2xl font-bold">Tables</h1>
        <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
          <DialogTrigger asChild>
            <Button>
              <Plus className="mr-2 h-4 w-4" />
              Create Table
            </Button>
          </DialogTrigger>
          <DialogContent>
            <DialogHeader>
              <DialogTitle>Create New Table</DialogTitle>
            </DialogHeader>
            <div className="grid gap-4 py-4">
              <div className="space-y-2">
                <Label htmlFor="name">Table Name</Label>
                <Input
                  id="name"
                  value={form.name}
                  onChange={(e) =>
                    setForm((f) => ({ ...f, name: e.target.value }))
                  }
                  placeholder="Main Table"
                />
              </div>
              <div className="grid grid-cols-2 gap-4">
                <div className="space-y-2">
                  <Label htmlFor="sb">Small Blind</Label>
                  <Input
                    id="sb"
                    type="number"
                    value={form.small_blind}
                    onChange={(e) =>
                      setForm((f) => ({
                        ...f,
                        small_blind: Number(e.target.value),
                      }))
                    }
                  />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="bb">Big Blind</Label>
                  <Input
                    id="bb"
                    type="number"
                    value={form.big_blind}
                    onChange={(e) =>
                      setForm((f) => ({
                        ...f,
                        big_blind: Number(e.target.value),
                      }))
                    }
                  />
                </div>
              </div>
              <div className="grid grid-cols-2 gap-4">
                <div className="space-y-2">
                  <Label htmlFor="minBuy">Min Buy-in</Label>
                  <Input
                    id="minBuy"
                    type="number"
                    value={form.min_buy_in}
                    onChange={(e) =>
                      setForm((f) => ({
                        ...f,
                        min_buy_in: Number(e.target.value),
                      }))
                    }
                  />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="maxBuy">Max Buy-in</Label>
                  <Input
                    id="maxBuy"
                    type="number"
                    value={form.max_buy_in}
                    onChange={(e) =>
                      setForm((f) => ({
                        ...f,
                        max_buy_in: Number(e.target.value),
                      }))
                    }
                  />
                </div>
              </div>
              <div className="space-y-2">
                <Label htmlFor="maxPlayers">Max Players</Label>
                <Input
                  id="maxPlayers"
                  type="number"
                  value={form.max_players}
                  onChange={(e) =>
                    setForm((f) => ({
                      ...f,
                      max_players: Number(e.target.value),
                    }))
                  }
                  min={2}
                  max={9}
                />
              </div>
              <Button
                onClick={handleCreate}
                disabled={
                  createTableMutation.isPending || !form.name.trim()
                }
              >
                {createTableMutation.isPending
                  ? "Creating..."
                  : "Create Table"}
              </Button>
            </div>
          </DialogContent>
        </Dialog>
      </div>

      <Card>
        <CardContent className="p-0">
          {isLoading ? (
            <div className="space-y-2 p-4">
              {Array.from({ length: 3 }).map((_, i) => (
                <Skeleton key={i} className="h-12 w-full" />
              ))}
            </div>
          ) : (
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Name</TableHead>
                  <TableHead>Status</TableHead>
                  <TableHead>Blinds</TableHead>
                  <TableHead>Players</TableHead>
                  <TableHead>Hand #</TableHead>
                  <TableHead className="w-12" />
                </TableRow>
              </TableHeader>
              <TableBody>
                {(tables ?? []).map((table) => (
                  <TableRow
                    key={table.id}
                    className="cursor-pointer"
                    onClick={() => navigate(`/tables/${table.id}`)}
                  >
                    <TableCell className="font-medium">{table.name}</TableCell>
                    <TableCell>
                      <Badge variant={statusColor(table.status)}>
                        {table.status}
                      </Badge>
                    </TableCell>
                    <TableCell className="text-muted-foreground">
                      {table.config.small_blind}/{table.config.big_blind}
                    </TableCell>
                    <TableCell>
                      {table.players.length}/{table.config.max_players}
                    </TableCell>
                    <TableCell className="text-muted-foreground">
                      {table.hand_number}
                    </TableCell>
                    <TableCell>
                      <Button
                        variant="ghost"
                        size="icon"
                        className="h-8 w-8 text-muted-foreground hover:text-destructive"
                        onClick={(e) => {
                          e.stopPropagation();
                          deleteTableMutation.mutate(table.id);
                        }}
                      >
                        <Trash2 className="h-4 w-4" />
                      </Button>
                    </TableCell>
                  </TableRow>
                ))}
                {(!tables || tables.length === 0) && (
                  <TableRow>
                    <TableCell
                      colSpan={6}
                      className="text-center text-muted-foreground py-8"
                    >
                      No tables created yet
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
