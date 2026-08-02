import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AdbSettings, AdbState } from "@/types/adb";
import type { DashboardState } from "@/types/dashboard";
import type { DeviceInfoState, DeviceUsage } from "@/types/device-info";
import type { DeviceCapabilities } from "@/types/device-capabilities";
import type { AppError } from "@/types/errors";
import type { AppFilter, AppNotify, AppProgress, AppSort, AppAction, InstalledApp, AppLabelUpdate } from "@/types/apps";
import type { FileContent, FileManagerState, FileNotify, FileProgress, FileEntry } from "@/types/files";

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

export async function connectWireless(hostPort: string): Promise<AdbState> {
  return invokeCommand<AdbState>("connect_wireless", { hostPort });
}

export async function pairWireless(hostPort: string, pairingCode: string): Promise<AdbState> {
  return invokeCommand<AdbState>("pair_wireless", { hostPort, pairingCode });
}

export async function setCustomAdbPath(path: string): Promise<AdbState> {
  return invokeCommand<AdbState>("set_custom_adb_path", { path });
}

export async function clearCustomAdbPath(): Promise<AdbState> {
  return invokeCommand<AdbState>("clear_custom_adb_path", {});
}

export async function selectDevice(serial: string): Promise<AdbState> {
  return invokeCommand<AdbState>("select_device", { serial });
}

export async function getDashboardState(): Promise<DashboardState> {
  return invokeCommand<DashboardState>("get_dashboard_state", {});
}

export async function getDeviceInfoState(): Promise<DeviceInfoState> {
  return invokeCommand<DeviceInfoState>("get_device_info_state", {});
}

export async function getDeviceUsage(): Promise<DeviceUsage> {
  return invokeCommand<DeviceUsage>("get_device_usage", {});
}

export async function getDeviceCapabilities(): Promise<DeviceCapabilities> {
  return invokeCommand<DeviceCapabilities>("get_device_capabilities", {});
}

export async function listInstalledApps(filter: AppFilter, sort: AppSort): Promise<InstalledApp[]> {
  return invokeCommand<InstalledApp[]>("list_installed_apps", { filter, sort });
}

export async function getInstalledApp(packageName: string): Promise<InstalledApp> {
  return invokeCommand<InstalledApp>("get_installed_app", { package: packageName });
}

export async function setAppEnabled(packageName: string, enabled: boolean): Promise<void> {
  return invokeCommand<void>("set_app_enabled", { package: packageName, enabled });
}

export async function forceStopApp(packageName: string): Promise<void> {
  return invokeCommand<void>("force_stop_app", { package: packageName });
}

export async function clearAppCache(packageName: string): Promise<void> {
  return invokeCommand<void>("clear_app_cache", { package: packageName });
}

export async function clearAppData(packageName: string): Promise<void> {
  return invokeCommand<void>("clear_app_data", { package: packageName });
}

export async function uninstallApp(packageName: string): Promise<void> {
  return invokeCommand<void>("uninstall_app", { package: packageName });
}

export function onAppProgress(callback: (event: AppProgress) => void): Promise<UnlistenFn> {
  return listen<AppProgress>("apps-progress", (event) => callback(event.payload));
}

export function onAppNotify(callback: (event: AppNotify) => void): Promise<UnlistenFn> {
  return listen<AppNotify>("apps://notify", (event) => callback(event.payload));
}

export function onAppLabels(callback: (event: AppLabelUpdate) => void): Promise<UnlistenFn> {
  return listen<AppLabelUpdate>("apps-labels", (event) => callback(event.payload));
}

export async function getFileManagerState(): Promise<FileManagerState> {
  return invokeCommand<FileManagerState>("file_manager_state", {});
}

export async function listDirectory(path: string): Promise<FileEntry[]> {
  return invokeCommand<FileEntry[]>("list_directory", { path });
}

export async function createDirectory(path: string): Promise<void> {
  return invokeCommand<void>("create_directory", { path });
}

export async function deletePath(path: string): Promise<void> {
  return invokeCommand<void>("delete_path", { path });
}

export async function uploadFile(deviceDir: string, filename: string, dataBase64: string): Promise<void> {
  return invokeCommand<void>("upload_file", { deviceDir, filename, dataBase64 });
}

export async function downloadFile(devicePath: string): Promise<FileContent> {
  return invokeCommand<FileContent>("download_file", { devicePath });
}

export function onFileProgress(callback: (event: FileProgress) => void): Promise<UnlistenFn> {
  return listen<FileProgress>("files://progress", (event) => callback(event.payload));
}

export function onFileNotify(callback: (event: FileNotify) => void): Promise<UnlistenFn> {
  return listen<FileNotify>("files://notify", (event) => callback(event.payload));
}
