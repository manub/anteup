import { useState, useCallback, useRef, useEffect } from "react";
import type { HandDetail, HandAction, CardDto } from "@/api/types";

export interface ReplayState {
  step: number;
  totalSteps: number;
  street: string;
  communityCards: CardDto[];
  pot: number;
  players: ReplayPlayer[];
  currentAction: HandAction | null;
  isPlaying: boolean;
}

interface ReplayPlayer {
  seat: number;
  bot_name: string;
  stack: number;
  hole_cards: CardDto[] | null;
  current_bet: number;
  is_folded: boolean;
}

export function useHandReplay(hand: HandDetail | undefined) {
  const [step, setStep] = useState(0);
  const [isPlaying, setIsPlaying] = useState(false);
  const timerRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const totalSteps = hand ? hand.actions.length + 1 : 0; // +1 for initial deal

  const getStateAtStep = useCallback(
    (s: number): ReplayState => {
      if (!hand) {
        return {
          step: 0,
          totalSteps: 0,
          street: "preflop",
          communityCards: [],
          pot: 0,
          players: [],
          currentAction: null,
          isPlaying: false,
        };
      }

      const players: ReplayPlayer[] = hand.players.map((p) => ({
        seat: p.seat,
        bot_name: p.bot_name,
        stack: 0,
        hole_cards: p.hole_cards,
        current_bet: 0,
        is_folded: false,
      }));

      let pot = 0;
      let street = "preflop";
      const communityCards: CardDto[] = [];
      let currentAction: HandAction | null = null;

      // Apply actions up to step s
      const actionsToApply = hand.actions.slice(0, Math.max(0, s));
      for (const action of actionsToApply) {
        currentAction = action;
        const player = players.find((p) => p.seat === action.seat);

        if (action.street !== street) {
          // Street changed, clear bets, add community cards
          for (const p of players) {
            p.current_bet = 0;
          }
          street = action.street;
          // Add community cards for the new street
          if (street === "flop" && hand.community_cards.length >= 3) {
            communityCards.length = 0;
            communityCards.push(...hand.community_cards.slice(0, 3));
          } else if (street === "turn" && hand.community_cards.length >= 4) {
            communityCards.length = 0;
            communityCards.push(...hand.community_cards.slice(0, 4));
          } else if (street === "river" && hand.community_cards.length >= 5) {
            communityCards.length = 0;
            communityCards.push(...hand.community_cards.slice(0, 5));
          }
        }

        if (player) {
          if (action.action === "fold") {
            player.is_folded = true;
          } else if (action.amount > 0) {
            player.current_bet += action.amount;
            pot += action.amount;
          }
        }
      }

      return {
        step: s,
        totalSteps,
        street,
        communityCards,
        pot,
        players,
        currentAction: s > 0 ? currentAction : null,
        isPlaying,
      };
    },
    [hand, totalSteps, isPlaying]
  );

  const stepForward = useCallback(() => {
    setStep((s) => Math.min(s + 1, totalSteps - 1));
  }, [totalSteps]);

  const stepBack = useCallback(() => {
    setStep((s) => Math.max(s - 1, 0));
  }, []);

  const play = useCallback(() => {
    setIsPlaying(true);
  }, []);

  const pause = useCallback(() => {
    setIsPlaying(false);
  }, []);

  const goToStep = useCallback(
    (s: number) => {
      setStep(Math.max(0, Math.min(s, totalSteps - 1)));
    },
    [totalSteps]
  );

  const reset = useCallback(() => {
    setStep(0);
    setIsPlaying(false);
  }, []);

  useEffect(() => {
    if (isPlaying) {
      timerRef.current = setInterval(() => {
        setStep((s) => {
          if (s >= totalSteps - 1) {
            setIsPlaying(false);
            return s;
          }
          return s + 1;
        });
      }, 1500);
    }
    return () => {
      if (timerRef.current) {
        clearInterval(timerRef.current);
        timerRef.current = null;
      }
    };
  }, [isPlaying, totalSteps]);

  return {
    state: getStateAtStep(step),
    stepForward,
    stepBack,
    play,
    pause,
    goToStep,
    reset,
  };
}
