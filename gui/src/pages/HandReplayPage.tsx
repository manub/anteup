import { useParams, useNavigate } from "react-router";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { ArrowLeft } from "lucide-react";
import { useHandDetail } from "@/api/hooks";
import { useHandReplay } from "@/hooks/useHandReplay";
import { HandReplay } from "@/components/hand-replay/HandReplay";
import { TimelineScrubber } from "@/components/hand-replay/TimelineScrubber";
import { ActionLog } from "@/components/hand-replay/ActionLog";
import { format } from "date-fns";

export function HandReplayPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { data: hand, isLoading } = useHandDetail(id!);
  const { state, stepForward, stepBack, play, pause, goToStep, reset } =
    useHandReplay(hand);

  if (isLoading) {
    return (
      <div className="space-y-6">
        <Skeleton className="h-8 w-48" />
        <Skeleton className="h-96" />
      </div>
    );
  }

  if (!hand) {
    return (
      <div className="text-center text-muted-foreground py-12">
        Hand not found
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center gap-4">
        <Button
          variant="ghost"
          size="icon"
          onClick={() => navigate("/hands")}
        >
          <ArrowLeft className="h-4 w-4" />
        </Button>
        <div>
          <h1 className="text-2xl font-bold">
            Hand #{hand.hand_number}
          </h1>
          <p className="text-sm text-muted-foreground">
            {format(new Date(hand.started_at), "MMM d, yyyy HH:mm:ss")} | Pot:{" "}
            {hand.pot_total.toLocaleString()}
          </p>
        </div>
      </div>

      {/* Replay View */}
      <Card>
        <CardContent className="p-4">
          <HandReplay state={state} />
        </CardContent>
      </Card>

      {/* Controls */}
      <Card>
        <CardContent className="p-4">
          <TimelineScrubber
            state={state}
            onStepForward={stepForward}
            onStepBack={stepBack}
            onPlay={play}
            onPause={pause}
            onGoToStep={goToStep}
            onReset={reset}
          />
        </CardContent>
      </Card>

      {/* Action Log and Player Results */}
      <div className="grid gap-4 md:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle className="text-lg">Actions</CardTitle>
          </CardHeader>
          <CardContent>
            <ActionLog actions={hand.actions} currentStep={state.step} />
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle className="text-lg">Results</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {hand.players.map((player) => (
                <div
                  key={player.bot_id}
                  className="flex items-center justify-between py-2 border-b border-border/50 last:border-0"
                >
                  <div className="flex items-center gap-2">
                    <span className="text-xs text-muted-foreground w-6">
                      S{player.seat}
                    </span>
                    <span className="font-medium">{player.bot_name}</span>
                  </div>
                  <span
                    className={`font-mono font-medium ${
                      player.chip_delta > 0
                        ? "text-green-400"
                        : player.chip_delta < 0
                        ? "text-red-400"
                        : "text-muted-foreground"
                    }`}
                  >
                    {player.chip_delta > 0 ? "+" : ""}
                    {player.chip_delta.toLocaleString()}
                  </span>
                </div>
              ))}
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
