import { create } from "zustand";
import { getDashboardState } from "@/services/tauri-commands";
import type { DashboardState } from "@/types/dashboard";
import type { AppError } from "@/types/errors";

type DashboardStoreStatus = "idle" | "loading" | "ready" | "error";

type DashboardStore = {
  status: DashboardStoreStatus;
  state: DashboardState | null;
  error: AppError | null;
  load: () => Promise<void>;
};

function asAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error) {
    const payload = error as { code: unknown; message?: unknown };

    return {
      code: typeof payload.code === "string" ? payload.code : "dashboard_store_error",
      message: typeof payload.message === "string" ? payload.message : "Dashboard operation failed.",
      details: error,
    };
  }

  if (typeof error === "object" && error !== null && "message" in error) {
    const message: unknown = (error as { message: unknown }).message;

    return {
      code: "dashboard_store_error",
      message: typeof message === "string" ? message : "Dashboard operation failed.",
      details: error,
    };
  }

  return {
    code: "dashboard_store_error",
    message: "Dashboard operation failed.",
    details: error,
  };
}

export const useDashboardStore = create<DashboardStore>((set) => ({
  status: "idle",
  state: null,
  error: null,
  load: async () => {
    set({ status: "loading", error: null });

    try {
      const state: DashboardState = await getDashboardState();

      set({ state, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
}));
