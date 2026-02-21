import { useEffect, useRef, useState } from "react";
import { AdminWebSocket } from "@/api/websocket";
import type { LiveTableState } from "@/api/types";

export function useTableWebSocket(tableId: string | undefined) {
  const [tableState, setTableState] = useState<LiveTableState | null>(null);
  const wsRef = useRef<AdminWebSocket | null>(null);

  useEffect(() => {
    if (!tableId) return;

    const ws = new AdminWebSocket(tableId);
    wsRef.current = ws;

    const unsub = ws.subscribe((data) => {
      setTableState(data);
    });

    ws.connect();

    return () => {
      unsub();
      ws.disconnect();
      wsRef.current = null;
    };
  }, [tableId]);

  return tableState;
}
