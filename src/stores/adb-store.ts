import { create } from "zustand";
import {
  clearCustomAdbPath,
  connectWireless,
  getAdbSettings,
  getDeviceCapabilities,
  pairWireless,
  reconnectDevice,
  refreshAdbState,
  selectDevice as selectDeviceCommand,
  setCustomAdbPath,
} from "@/services/tauri-commands";
import type { AdbSettings, AdbState } from "@/types/adb";
import type { DeviceCapabilities } from "@/types/device-capabilities";
import type { AppError } from "@/types/errors";

type AdbStoreStatus = "idle" | "loading" | "ready" | "error";

type AdbStore = {
  status: AdbStoreStatus;
  settings: AdbSettings | null;
  state: AdbState | null;
  capabilities: DeviceCapabilities | null;
  error: AppError | null;
  load: () => Promise<void>;
  refresh: () => Promise<void>;
  poll: () => Promise<AdbState | null>;
  reconnect: () => Promise<void>;
  connect: (hostPort: string) => Promise<void>;
  pair: (hostPort: string, pairingCode: string) => Promise<void>;
  selectDevice: (serial: string) => Promise<void>;
  setCustomPath: (path: string) => Promise<void>;
  clearCustomPath: () => Promise<void>;
};

/**
 * Fetch device capabilities only when a device is connected. Capabilities
 * probing runs ADB shell commands, so it is skipped for non-connected states
 * and failures are swallowed (capabilities stay null, UI degrades gracefully).
 */
async function loadCapabilitiesIfConnected(state: AdbState): Promise<DeviceCapabilities | null> {
  if (state.status !== "connected") {
    return null;
  }

  try {
    return await getDeviceCapabilities();
  } catch {
    return null;
  }
}

function asAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error) {
    const payload = error as { code: unknown; message?: unknown };

    return {
      code: typeof payload.code === "string" ? payload.code : "adb_store_error",
      message: typeof payload.message === "string" ? payload.message : "ADB operation failed.",
      details: error,
    };
  }

  if (typeof error === "object" && error !== null && "message" in error) {
    const message: unknown = (error as { message: unknown }).message;

    return {
      code: "adb_store_error",
      message: typeof message === "string" ? message : "ADB operation failed.",
      details: error,
    };
  }

  return {
    code: "adb_store_error",
    message: "ADB operation failed.",
    details: error,
  };
}

export const useAdbStore = create<AdbStore>((set, get) => ({
  status: "idle",
  settings: null,
  state: null,
  capabilities: null,
  error: null,
  load: async () => {
    set({ status: "loading", error: null });

    try {
      const settings: AdbSettings = await getAdbSettings();
      const state: AdbState = await refreshAdbState();
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ settings, state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  refresh: async () => {
    set({ status: "loading", error: null });

    try {
      const state: AdbState = await refreshAdbState();
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  poll: async () => {
    try {
      const state: AdbState = await refreshAdbState();
      const previous: AdbState | null = get().state;

      const didChange: boolean =
        previous === null ||
        previous.status !== state.status ||
        previous.selectedDevice?.serialNumber !== state.selectedDevice?.serialNumber;

      const capabilities: DeviceCapabilities | null = didChange
        ? await loadCapabilitiesIfConnected(state)
        : get().capabilities;

      set({ state, capabilities, status: "ready", error: null });

      return state;
    } catch {
      // keep the last known state; transient ADB failures are silent during polling
      return null;
    }
  },
  reconnect: async () => {
    set({ status: "loading", error: null });

    try {
      const state: AdbState = await reconnectDevice();
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  connect: async (hostPort: string) => {
    set({ status: "loading", error: null });

    try {
      const state: AdbState = await connectWireless(hostPort);
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
      throw error;
    }
  },
  pair: async (hostPort: string, pairingCode: string) => {
    set({ status: "loading", error: null });

    try {
      const state: AdbState = await pairWireless(hostPort, pairingCode);
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
      throw error;
    }
  },
  selectDevice: async (serial: string) => {
    set({ status: "loading", error: null });

    try {
      const state: AdbState = await selectDeviceCommand(serial);
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
      throw error;
    }
  },
  setCustomPath: async (path: string) => {
    set({ status: "loading", error: null });

    try {
      const state: AdbState = await setCustomAdbPath(path);
      const settings: AdbSettings = await getAdbSettings();
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ settings, state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  clearCustomPath: async () => {
    set({ status: "loading", error: null });

    try {
      const state: AdbState = await clearCustomAdbPath();
      const settings: AdbSettings = await getAdbSettings();
      const capabilities: DeviceCapabilities | null = await loadCapabilitiesIfConnected(state);

      set({ settings, state, capabilities, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
}));
