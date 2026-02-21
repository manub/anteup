import { describe, it, expect } from "vitest";
import { setAuthToken, getAuthToken } from "@/api/client";

describe("API client", () => {
  it("stores and retrieves auth token", () => {
    setAuthToken(null);
    expect(getAuthToken()).toBeNull();

    setAuthToken("test-token-123");
    expect(getAuthToken()).toBe("test-token-123");

    setAuthToken(null);
    expect(getAuthToken()).toBeNull();
  });

  it("handles empty string token", () => {
    setAuthToken("");
    expect(getAuthToken()).toBe("");
  });
});
