import { describe, it, expect } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { useHandReplay } from "@/hooks/useHandReplay";
import type { HandDetail } from "@/api/types";

const mockHand: HandDetail = {
  id: "hand-1",
  table_id: "table-1",
  hand_number: 42,
  started_at: "2026-02-21T10:00:00Z",
  ended_at: "2026-02-21T10:01:00Z",
  community_cards: [
    { rank: "T", suit: "s" },
    { rank: "7", suit: "h" },
    { rank: "2", suit: "c" },
    { rank: "K", suit: "d" },
    { rank: "5", suit: "s" },
  ],
  pot_total: 500,
  players: [
    {
      bot_id: "bot-1",
      bot_name: "AlphaBot",
      seat: 0,
      hole_cards: [
        { rank: "A", suit: "h" },
        { rank: "K", suit: "s" },
      ],
      chip_delta: 250,
    },
    {
      bot_id: "bot-2",
      bot_name: "BetaBot",
      seat: 1,
      hole_cards: [
        { rank: "Q", suit: "d" },
        { rank: "J", suit: "c" },
      ],
      chip_delta: -250,
    },
  ],
  actions: [
    { seat: 0, bot_name: "AlphaBot", action: "raise", amount: 200, street: "preflop" },
    { seat: 1, bot_name: "BetaBot", action: "call", amount: 200, street: "preflop" },
    { seat: 0, bot_name: "AlphaBot", action: "bet", amount: 100, street: "flop" },
    { seat: 1, bot_name: "BetaBot", action: "fold", amount: 0, street: "flop" },
  ],
};

describe("useHandReplay", () => {
  it("initializes at step 0 with empty state when no hand provided", () => {
    const { result } = renderHook(() => useHandReplay(undefined));
    expect(result.current.state.step).toBe(0);
    expect(result.current.state.totalSteps).toBe(0);
    expect(result.current.state.players).toHaveLength(0);
  });

  it("initializes with correct total steps", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));
    // 4 actions + 1 initial deal = 5 total steps
    expect(result.current.state.totalSteps).toBe(5);
    expect(result.current.state.step).toBe(0);
  });

  it("starts at deal state with no action", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));
    expect(result.current.state.currentAction).toBeNull();
    expect(result.current.state.street).toBe("preflop");
    expect(result.current.state.pot).toBe(0);
    expect(result.current.state.communityCards).toHaveLength(0);
  });

  it("steps forward through actions", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    act(() => {
      result.current.stepForward();
    });

    expect(result.current.state.step).toBe(1);
    expect(result.current.state.currentAction?.bot_name).toBe("AlphaBot");
    expect(result.current.state.currentAction?.action).toBe("raise");
    expect(result.current.state.pot).toBe(200);
  });

  it("steps backward", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    act(() => {
      result.current.stepForward();
      result.current.stepForward();
    });
    expect(result.current.state.step).toBe(2);

    act(() => {
      result.current.stepBack();
    });
    expect(result.current.state.step).toBe(1);
  });

  it("does not step below 0", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    act(() => {
      result.current.stepBack();
    });
    expect(result.current.state.step).toBe(0);
  });

  it("does not step past totalSteps", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    for (let i = 0; i < 10; i++) {
      act(() => {
        result.current.stepForward();
      });
    }
    expect(result.current.state.step).toBe(4); // totalSteps - 1
  });

  it("shows community cards on flop", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    // Step to flop action (step 3)
    act(() => {
      result.current.goToStep(3);
    });

    expect(result.current.state.street).toBe("flop");
    expect(result.current.state.communityCards).toHaveLength(3);
    expect(result.current.state.communityCards[0].rank).toBe("T");
  });

  it("marks player as folded", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    // Step to the fold action (step 4)
    act(() => {
      result.current.goToStep(4);
    });

    const betaBot = result.current.state.players.find(
      (p) => p.bot_name === "BetaBot"
    );
    expect(betaBot?.is_folded).toBe(true);
  });

  it("resets to initial state", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    act(() => {
      result.current.goToStep(3);
    });
    expect(result.current.state.step).toBe(3);

    act(() => {
      result.current.reset();
    });
    expect(result.current.state.step).toBe(0);
    expect(result.current.state.isPlaying).toBe(false);
  });

  it("goToStep clamps to valid range", () => {
    const { result } = renderHook(() => useHandReplay(mockHand));

    act(() => {
      result.current.goToStep(100);
    });
    expect(result.current.state.step).toBe(4);

    act(() => {
      result.current.goToStep(-5);
    });
    expect(result.current.state.step).toBe(0);
  });
});
