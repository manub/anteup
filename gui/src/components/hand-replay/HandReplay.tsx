import { motion, AnimatePresence } from "framer-motion";
import { PlayingCard } from "@/components/table/Card";
import { Badge } from "@/components/ui/badge";
import type { ReplayState } from "@/hooks/useHandReplay";

interface HandReplayProps {
  state: ReplayState;
}

const seatPositions = [
  { top: "85%", left: "50%" },
  { top: "75%", left: "15%" },
  { top: "45%", left: "5%" },
  { top: "15%", left: "15%" },
  { top: "5%", left: "40%" },
  { top: "5%", left: "60%" },
  { top: "15%", left: "85%" },
  { top: "45%", left: "95%" },
  { top: "75%", left: "85%" },
];

export function HandReplay({ state }: HandReplayProps) {
  return (
    <div className="relative w-full aspect-[2/1] max-w-3xl mx-auto min-h-[400px]">
      {/* Felt oval */}
      <div className="absolute inset-[10%] rounded-[50%] bg-felt border-4 border-felt-foreground/20 shadow-lg">
        <div className="flex flex-col items-center justify-center h-full gap-2">
          {/* Community cards with animation */}
          <div className="flex gap-1">
            <AnimatePresence mode="popLayout">
              {state.communityCards.map((card, i) => (
                <motion.div
                  key={`${card.rank}${card.suit}`}
                  initial={{ rotateY: 180, opacity: 0 }}
                  animate={{ rotateY: 0, opacity: 1 }}
                  transition={{ duration: 0.4, delay: i * 0.1 }}
                >
                  <PlayingCard card={card} size="md" />
                </motion.div>
              ))}
            </AnimatePresence>
            {Array.from({
              length: 5 - state.communityCards.length,
            }).map((_, i) => (
              <div
                key={`empty-${i}`}
                className="h-14 w-10 rounded-md border border-dashed border-felt-foreground/20"
              />
            ))}
          </div>

          {/* Pot */}
          <motion.div
            className="text-center"
            key={state.pot}
            initial={{ scale: 1.2 }}
            animate={{ scale: 1 }}
            transition={{ duration: 0.2 }}
          >
            <span className="text-xs text-felt-foreground/60">POT</span>
            <p className="text-lg font-bold font-mono text-gold">
              {state.pot.toLocaleString()}
            </p>
          </motion.div>

          <Badge variant="secondary" className="text-xs">
            {state.street}
          </Badge>
        </div>
      </div>

      {/* Seats */}
      {state.players.map((player) => {
        const pos = seatPositions[player.seat];
        if (!pos) return null;

        const isActing =
          state.currentAction?.seat === player.seat;

        return (
          <motion.div
            key={player.seat}
            className="absolute z-10"
            style={{
              top: pos.top,
              left: pos.left,
              transform: "translate(-50%, -50%)",
            }}
            animate={
              isActing
                ? { scale: 1.05 }
                : { scale: 1 }
            }
            transition={{ duration: 0.2 }}
          >
            <div
              className={`flex flex-col items-center gap-1 p-2 rounded-lg min-w-[100px] ${
                isActing
                  ? "bg-gold/20 ring-2 ring-gold"
                  : "bg-card/80"
              } ${player.is_folded ? "opacity-40" : ""}`}
            >
              <span className="text-xs font-medium truncate max-w-[90px]">
                {player.bot_name}
              </span>
              <div className="flex gap-0.5">
                {player.hole_cards && !player.is_folded ? (
                  player.hole_cards.map((card, i) => (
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
                {player.stack.toLocaleString()}
              </span>
              {player.current_bet > 0 && (
                <Badge variant="outline" className="text-xs">
                  {player.current_bet.toLocaleString()}
                </Badge>
              )}

              {/* Current action indicator */}
              <AnimatePresence>
                {isActing && state.currentAction && (
                  <motion.div
                    initial={{ opacity: 0, y: -5 }}
                    animate={{ opacity: 1, y: 0 }}
                    exit={{ opacity: 0 }}
                    className="absolute -bottom-6"
                  >
                    <Badge className="text-xs bg-gold text-gold-foreground">
                      {state.currentAction.action}
                      {state.currentAction.amount > 0 &&
                        ` ${state.currentAction.amount.toLocaleString()}`}
                    </Badge>
                  </motion.div>
                )}
              </AnimatePresence>
            </div>
          </motion.div>
        );
      })}
    </div>
  );
}
