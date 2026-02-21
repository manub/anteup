import { Badge } from "@/components/ui/badge";
import { ScrollArea } from "@/components/ui/scroll-area";
import type { HandAction } from "@/api/types";

interface ActionLogProps {
  actions: HandAction[];
  currentStep: number;
}

export function ActionLog({ actions, currentStep }: ActionLogProps) {
  return (
    <ScrollArea className="h-64">
      <div className="space-y-1">
        {actions.map((action, i) => {
          const isActive = i === currentStep - 1;
          const isPast = i < currentStep;

          return (
            <div
              key={i}
              className={`flex items-center gap-2 text-sm py-1.5 px-2 rounded ${
                isActive
                  ? "bg-gold/10 ring-1 ring-gold/30"
                  : isPast
                  ? ""
                  : "opacity-40"
              }`}
            >
              <span className="text-xs text-muted-foreground w-6">
                {i + 1}
              </span>
              <Badge variant="outline" className="text-xs w-16 justify-center">
                {action.street}
              </Badge>
              <span className="font-medium text-gold">
                {action.bot_name}
              </span>
              <span className="text-muted-foreground">{action.action}</span>
              {action.amount > 0 && (
                <span className="font-mono text-foreground">
                  {action.amount.toLocaleString()}
                </span>
              )}
            </div>
          );
        })}
        {actions.length === 0 && (
          <p className="text-center text-muted-foreground py-4">
            No actions in this hand
          </p>
        )}
      </div>
    </ScrollArea>
  );
}
