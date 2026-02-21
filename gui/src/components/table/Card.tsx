import type { CardDto } from "@/api/types";

const suitSymbols: Record<string, string> = {
  h: "\u2665",
  d: "\u2666",
  c: "\u2663",
  s: "\u2660",
};

const suitColors: Record<string, string> = {
  h: "text-red-500",
  d: "text-blue-400",
  c: "text-green-400",
  s: "text-foreground",
};

interface PlayingCardProps {
  card?: CardDto | null;
  faceDown?: boolean;
  size?: "sm" | "md" | "lg";
}

export function PlayingCard({ card, faceDown, size = "md" }: PlayingCardProps) {
  const sizeClasses = {
    sm: "h-10 w-7 text-xs",
    md: "h-14 w-10 text-sm",
    lg: "h-20 w-14 text-base",
  };

  if (faceDown || !card) {
    return (
      <div
        className={`${sizeClasses[size]} rounded-md border border-border bg-felt flex items-center justify-center`}
      >
        <div className="w-3/4 h-3/4 rounded-sm bg-felt-foreground/10 border border-felt-foreground/20" />
      </div>
    );
  }

  const suit = suitSymbols[card.suit] ?? card.suit;
  const color = suitColors[card.suit] ?? "text-foreground";

  return (
    <div
      className={`${sizeClasses[size]} rounded-md border border-border bg-white flex flex-col items-center justify-center gap-0.5 font-bold ${color}`}
    >
      <span>{card.rank}</span>
      <span>{suit}</span>
    </div>
  );
}
