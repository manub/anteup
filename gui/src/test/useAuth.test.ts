import { describe, it, expect, beforeEach } from "vitest";
import { renderHook, act } from "@testing-library/react";
import { useAuth } from "@/hooks/useAuth";
import { setAuthToken, getAuthToken } from "@/api/client";

describe("useAuth", () => {
  beforeEach(() => {
    setAuthToken(null);
  });

  it("starts unauthenticated when no token exists", () => {
    const { result } = renderHook(() => useAuth());
    expect(result.current.isAuthenticated).toBe(false);
  });

  it("starts authenticated when token exists", () => {
    setAuthToken("test-token");
    const { result } = renderHook(() => useAuth());
    expect(result.current.isAuthenticated).toBe(true);
  });

  it("login sets token and marks authenticated", () => {
    const { result } = renderHook(() => useAuth());

    act(() => {
      result.current.login("new-token");
    });

    expect(result.current.isAuthenticated).toBe(true);
    expect(getAuthToken()).toBe("new-token");
  });

  it("logout clears token and marks unauthenticated", () => {
    setAuthToken("existing-token");
    const { result } = renderHook(() => useAuth());

    act(() => {
      result.current.logout();
    });

    expect(result.current.isAuthenticated).toBe(false);
    expect(getAuthToken()).toBeNull();
  });
});
