import { invoke } from "@tauri-apps/api/core";
import type { AdbSettings, AdbState } from "@/types/adb";
import type { DashboardState } from "@/types/dashboard";
import type { DeviceInfoState } from "@/types/device-info";
import type { AppError } from "@/types/errors";

export async function invokeCommand<TResult>(commandName: string, args: Record<string, unknown>): Promise<TResult> {
  try {
    return await invoke<TResult>(commandName, args);
  } catch (error: unknown) {
    throw normalizeTauriError(error);
  }
}

function normalizeTauriError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error) {
    const payload = error as { code: unknown; message?: unknown };
    const code: string = typeof payload.code === "string" ? payload.code : "tauri_command_failed";
    const message: string =
      typeof payload.message === "string" ? payload.message : "The desktop command failed.";

    return {
      code,
      message,
      details: error,
    };
  }

  if (typeof error === "object" && error !== null && "message" in error) {
    const message: unknown = (error as { message: unknown }).message;

    if (typeof message === "string") {
      return {
        code: "tauri_command_failed",
        message,
        details: error,
      };
    }
  }

  if (typeof error === "string") {
    return {
      code: "tauri_command_failed",
      message: error,
      details: error,
    };
  }

  return {
    code: "tauri_command_failed",
    message: "The desktop command failed with an unknown error.",
    details: error,
  };
}

export async function getAdbSettings(): Promise<AdbSettings> {
  return invokeCommand<AdbSettings>("get_adb_settings", {});
}

export async function refreshAdbState(): Promise<AdbState> {
  return invokeCommand<AdbState>("refresh_adb_state", {});
}

export async function reconnectDevice(): Promise<AdbState> {
  return invokeCommand<AdbState>("reconnect_device", {});
}

export async function setCustomAdbPath(path: string): Promise<AdbState> {
  return invokeCommand<AdbState>("set_custom_adb_path", { path });
}

export async function clearCustomAdbPath(): Promise<AdbState> {
  return invokeCommand<AdbState>("clear_custom_adb_path", {});
}

export async function getDashboardState(): Promise<DashboardState> {
  return invokeCommand<DashboardState>("get_dashboard_state", {});
}

export async function getDeviceInfoState(): Promise<DeviceInfoState> {
  return invokeCommand<DeviceInfoState>("get_device_info_state", {});
}
