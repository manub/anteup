import { describe, it, expect } from "vitest";
import { render, screen } from "@testing-library/react";
import { PlayingCard } from "@/components/table/Card";

describe("PlayingCard", () => {
  it("renders a card with rank and suit", () => {
    render(<PlayingCard card={{ rank: "A", suit: "h" }} />);
    expect(screen.getByText("A")).toBeInTheDocument();
    // Heart symbol
    expect(screen.getByText("\u2665")).toBeInTheDocument();
  });

  it("renders face-down card when faceDown is true", () => {
    const { container } = render(<PlayingCard faceDown />);
    expect(container.querySelector(".bg-felt")).toBeTruthy();
    expect(screen.queryByText("A")).not.toBeInTheDocument();
  });

  it("renders face-down card when card is null", () => {
    const { container } = render(<PlayingCard card={null} />);
    expect(container.querySelector(".bg-felt")).toBeTruthy();
  });

  it("uses correct suit symbols", () => {
    const { rerender } = render(
      <PlayingCard card={{ rank: "K", suit: "s" }} />
    );
    expect(screen.getByText("\u2660")).toBeInTheDocument(); // spade

    rerender(<PlayingCard card={{ rank: "K", suit: "d" }} />);
    expect(screen.getByText("\u2666")).toBeInTheDocument(); // diamond

    rerender(<PlayingCard card={{ rank: "K", suit: "c" }} />);
    expect(screen.getByText("\u2663")).toBeInTheDocument(); // club
  });

  it("applies size classes", () => {
    const { container: sm } = render(
      <PlayingCard card={{ rank: "A", suit: "h" }} size="sm" />
    );
    expect(sm.firstChild).toHaveClass("h-10");

    const { container: lg } = render(
      <PlayingCard card={{ rank: "A", suit: "h" }} size="lg" />
    );
    expect(lg.firstChild).toHaveClass("h-20");
  });
});
