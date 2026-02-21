import type { LiveTableState, LiveSeatState } from "@/api/types";
import { PlayingCard } from "./Card";
import { Badge } from "@/components/ui/badge";

interface TableViewProps {
  state: LiveTableState;
}

// Position seats around an oval table
// Seats 0-8 mapped to positions around the oval
const seatPositions = [
  { top: "85%", left: "50%", transform: "translate(-50%, -50%)" }, // 0 - bottom center
  { top: "75%", left: "15%", transform: "translate(-50%, -50%)" }, // 1 - bottom left
  { top: "45%", left: "5%", transform: "translate(-50%, -50%)" },  // 2 - middle left
  { top: "15%", left: "15%", transform: "translate(-50%, -50%)" }, // 3 - top left
  { top: "5%", left: "40%", transform: "translate(-50%, -50%)" },  // 4 - top center-left
  { top: "5%", left: "60%", transform: "translate(-50%, -50%)" },  // 5 - top center-right
  { top: "15%", left: "85%", transform: "translate(-50%, -50%)" }, // 6 - top right
  { top: "45%", left: "95%", transform: "translate(-50%, -50%)" }, // 7 - middle right
  { top: "75%", left: "85%", transform: "translate(-50%, -50%)" }, // 8 - bottom right
];

function SeatView({
  seat,
  isCurrentActor,
}: {
  seat: LiveSeatState;
  isCurrentActor: boolean;
}) {
  return (
    <div
      className={`flex flex-col items-center gap-1 p-2 rounded-lg min-w-[100px] ${
        isCurrentActor
          ? "bg-gold/20 ring-2 ring-gold"
          : "bg-card/80"
      } ${seat.is_folded ? "opacity-40" : ""}`}
    >
      <span className="text-xs font-medium truncate max-w-[90px]">
        {seat.bot_name}
      </span>
      <div className="flex gap-0.5">
        {seat.hole_cards ? (
          seat.hole_cards.map((card, i) => (
            <PlayingCard key={i} card={card} size="sm" />
          ))
        ) : (
          <>
            <PlayingCard faceDown size="sm" />
            <PlayingCard faceDown size="sm" />
          </>
        )}
      </div>
      <span className="text-xs font-mono text-gold">
        {seat.stack.toLocaleString()}
      </span>
      {seat.current_bet > 0 && (
        <Badge variant="outline" className="text-xs">
          Bet: {seat.current_bet.toLocaleString()}
        </Badge>
      )}
      {seat.is_all_in && (
        <Badge variant="destructive" className="text-xs">
          ALL IN
        </Badge>
      )}
    </div>
  );
}

export function TableView({ state }: TableViewProps) {
  return (
    <div className="relative w-full aspect-[2/1] max-w-3xl mx-auto min-h-[400px]">
      {/* Felt oval */}
      <div className="absolute inset-[10%] rounded-[50%] bg-felt border-4 border-felt-foreground/20 shadow-lg">
        <div className="flex flex-col items-center justify-center h-full gap-2">
          {/* Community cards */}
          <div className="flex gap-1">
            {state.community_cards.map((card, i) => (
              <PlayingCard key={i} card={card} size="md" />
            ))}
            {/* Empty placeholders */}
            {Array.from({ length: 5 - state.community_cards.length }).map(
              (_, i) => (
                <div
                  key={`empty-${i}`}
                  className="h-14 w-10 rounded-md border border-dashed border-felt-foreground/20"
                />
              )
            )}
          </div>
          {/* Pot */}
          <div className="text-center">
            <span className="text-xs text-felt-foreground/60">POT</span>
            <p className="text-lg font-bold font-mono text-gold">
              {state.pot.toLocaleString()}
            </p>
          </div>
          {/* Street indicator */}
          <Badge variant="secondary" className="text-xs">
            {state.street} - Hand #{state.hand_number}
          </Badge>
        </div>
      </div>

      {/* Seats */}
      {state.players.map((player) => {
        const pos = seatPositions[player.seat];
        if (!pos) return null;
        return (
          <div
            key={player.seat}
            className="absolute z-10"
            style={pos}
          >
            <SeatView
              seat={player}
              isCurrentActor={state.current_actor === player.seat}
            />
          </div>
        );
      })}
    </div>
  );
}
