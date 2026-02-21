import { Button } from "@/components/ui/button";
import {
  Play,
  Pause,
  SkipBack,
  SkipForward,
  RotateCcw,
} from "lucide-react";
import type { ReplayState } from "@/hooks/useHandReplay";

interface TimelineScrubberProps {
  state: ReplayState;
  onStepForward: () => void;
  onStepBack: () => void;
  onPlay: () => void;
  onPause: () => void;
  onGoToStep: (step: number) => void;
  onReset: () => void;
}

export function TimelineScrubber({
  state,
  onStepForward,
  onStepBack,
  onPlay,
  onPause,
  onGoToStep,
  onReset,
}: TimelineScrubberProps) {
  return (
    <div className="space-y-3">
      {/* Scrubber bar */}
      <div className="relative w-full">
        <input
          type="range"
          min={0}
          max={Math.max(0, state.totalSteps - 1)}
          value={state.step}
          onChange={(e) => onGoToStep(Number(e.target.value))}
          className="w-full accent-gold h-2 cursor-pointer"
        />
        <div className="flex justify-between text-xs text-muted-foreground mt-1">
          <span>Deal</span>
          <span>
            Step {state.step}/{Math.max(0, state.totalSteps - 1)}
          </span>
          <span>End</span>
        </div>
      </div>

      {/* Controls */}
      <div className="flex items-center justify-center gap-2">
        <Button
          variant="outline"
          size="icon"
          onClick={onReset}
          className="h-8 w-8"
        >
          <RotateCcw className="h-4 w-4" />
        </Button>
        <Button
          variant="outline"
          size="icon"
          onClick={onStepBack}
          disabled={state.step <= 0}
          className="h-8 w-8"
        >
          <SkipBack className="h-4 w-4" />
        </Button>
        {state.isPlaying ? (
          <Button
            variant="default"
            size="icon"
            onClick={onPause}
            className="h-10 w-10"
          >
            <Pause className="h-5 w-5" />
          </Button>
        ) : (
          <Button
            variant="default"
            size="icon"
            onClick={onPlay}
            disabled={state.step >= state.totalSteps - 1}
            className="h-10 w-10"
          >
            <Play className="h-5 w-5" />
          </Button>
        )}
        <Button
          variant="outline"
          size="icon"
          onClick={onStepForward}
          disabled={state.step >= state.totalSteps - 1}
          className="h-8 w-8"
        >
          <SkipForward className="h-4 w-4" />
        </Button>
      </div>

      {/* Current action description */}
      {state.currentAction && (
        <div className="text-center text-sm">
          <span className="text-gold font-medium">
            {state.currentAction.bot_name}
          </span>{" "}
          <span className="text-muted-foreground">
            {state.currentAction.action}
            {state.currentAction.amount > 0 &&
              ` ${state.currentAction.amount.toLocaleString()}`}
          </span>
        </div>
      )}
    </div>
  );
}
