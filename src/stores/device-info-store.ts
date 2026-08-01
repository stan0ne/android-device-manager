import { create } from "zustand";
import { getDeviceInfoState, getDeviceUsage } from "@/services/tauri-commands";
import type { DeviceInfoState, DeviceUsage } from "@/types/device-info";
import type { AppError } from "@/types/errors";

type DeviceInfoStoreStatus = "idle" | "loading" | "ready" | "error";

type DeviceInfoStore = {
  status: DeviceInfoStoreStatus;
  state: DeviceInfoState | null;
  usage: DeviceUsage | null;
  error: AppError | null;
  load: () => Promise<void>;
  refreshUsage: () => Promise<void>;
};

function asAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error) {
    const payload = error as { code: unknown; message?: unknown };

    return {
      code: typeof payload.code === "string" ? payload.code : "device_info_store_error",
      message: typeof payload.message === "string" ? payload.message : "Device information operation failed.",
      details: error,
    };
  }

  if (typeof error === "object" && error !== null && "message" in error) {
    const message: unknown = (error as { message: unknown }).message;

    return {
      code: "device_info_store_error",
      message: typeof message === "string" ? message : "Device information operation failed.",
      details: error,
    };
  }

  return {
    code: "device_info_store_error",
    message: "Device information operation failed.",
    details: error,
  };
}

export const useDeviceInfoStore = create<DeviceInfoStore>((set) => ({
  status: "idle",
  state: null,
  usage: null,
  error: null,
  load: async () => {
    set({ status: "loading", error: null });

    try {
      const state: DeviceInfoState = await getDeviceInfoState();

      set({ state, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  refreshUsage: async () => {
    try {
      const usage: DeviceUsage = await getDeviceUsage();

      set({ usage, error: null });
    } catch (error: unknown) {
      set({ error: asAppError(error) });
    }
  },
}));
