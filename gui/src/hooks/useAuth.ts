import { useState, useCallback } from "react";
import { setAuthToken, getAuthToken } from "@/api/client";

export function useAuth() {
  const [isAuthenticated, setIsAuthenticated] = useState(
    () => getAuthToken() !== null
  );

  const login = useCallback((token: string) => {
    setAuthToken(token);
    setIsAuthenticated(true);
  }, []);

  const logout = useCallback(() => {
    setAuthToken(null);
    setIsAuthenticated(false);
  }, []);

  return { isAuthenticated, login, logout };
}
