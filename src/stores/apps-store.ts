import { create } from "zustand";
import {
  clearAppCache,
  clearAppData,
  forceStopApp,
  listInstalledApps,
  setAppEnabled,
  uninstallApp,
} from "@/services/tauri-commands";
import type { AppAction, AppFilter, AppNotify, AppProgress, AppSort, InstalledApp, AppLabelUpdate } from "@/types/apps";
import type { AppError } from "@/types/errors";

type AppsStoreStatus = "idle" | "loading" | "ready" | "error";

type AppsStore = {
  status: AppsStoreStatus;
  apps: InstalledApp[];
  filter: AppFilter;
  sort: AppSort;
  selectedPackage: string | null;
  detail: InstalledApp | null;
  detailLoading: boolean;
  progress: AppProgress | null;
  notifications: AppNotify[];
  error: AppError | null;
  load: () => Promise<void>;
  setFilter: (patch: Partial<AppFilter>) => void;
  setSort: (sort: AppSort) => void;
  select: (packageName: string | null) => void;
  openDetail: (packageName: string) => void;
  runAction: (action: AppAction, packageName: string) => Promise<void>;
  dismissNotification: (index: number) => void;
  setProgress: (progress: AppProgress | null) => void;
  pushNotification: (notification: AppNotify) => void;
  applyLabel: (update: AppLabelUpdate) => void;
};

const emptyFilter: AppFilter = { appType: null, enabled: null, query: "" };
const defaultSort: AppSort = { field: "install_time", ascending: false };

export const useAppsStore = create<AppsStore>((set, get) => ({
  status: "idle",
  apps: [],
  filter: emptyFilter,
  sort: defaultSort,
  selectedPackage: null,
  detail: null,
  detailLoading: false,
  progress: null,
  notifications: [],
  error: null,
  load: async () => {
    set({ status: "loading", error: null });

    try {
      const apps: InstalledApp[] = await listInstalledApps(get().filter, get().sort);
      set({ apps, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  setFilter: (patch: Partial<AppFilter>) => set((state) => ({ filter: { ...state.filter, ...patch } })),
  setSort: (sort: AppSort) => set({ sort }),
  select: (packageName: string | null) => set({ selectedPackage: packageName, detail: null }),
  openDetail: (packageName: string) => {
    const detail: InstalledApp | undefined = get().apps.find((app) => app.packageName === packageName);
    set({ selectedPackage: packageName, detail: detail ?? null, detailLoading: false });
  },
  runAction: async (action: AppAction, packageName: string) => {
    try {
      switch (action) {
        case "enable":
          await setAppEnabled(packageName, true);
          patchApp(set, get, packageName, { enabled: true });
          get().pushNotification({ level: "success", message: `${packageName} enabled` });
          break;
        case "disable":
          await setAppEnabled(packageName, false);
          patchApp(set, get, packageName, { enabled: false });
          get().pushNotification({ level: "success", message: `${packageName} disabled` });
          break;
        case "force_stop":
          await forceStopApp(packageName);
          get().pushNotification({ level: "success", message: `${packageName} stopped` });
          break;
        case "clear_cache":
          await clearAppCache(packageName);
          get().pushNotification({ level: "success", message: `${packageName} cache cleared` });
          break;
        case "clear_data":
          await clearAppData(packageName);
          get().pushNotification({ level: "success", message: `${packageName} data cleared` });
          break;
        case "uninstall": {
          await uninstallApp(packageName);
          set((state) => ({
            apps: state.apps.filter((app) => app.packageName !== packageName),
            selectedPackage: state.selectedPackage === packageName ? null : state.selectedPackage,
            detail: state.detail?.packageName === packageName ? null : state.detail,
          }));
          get().pushNotification({ level: "success", message: `${packageName} uninstalled` });
          break;
        }
      }

      if (action !== "uninstall" && get().selectedPackage === packageName) {
        get().openDetail(packageName);
      }
    } catch (error: unknown) {
      get().pushNotification({ level: "error", message: asAppError(error).message });
      throw error;
    }
  },
  dismissNotification: (index: number) =>
    set((state) => ({ notifications: state.notifications.filter((_, i) => i !== index) })),
  setProgress: (progress: AppProgress | null) => set({ progress }),
  pushNotification: (notification: AppNotify) =>
    set((state) => ({ notifications: [...state.notifications, notification].slice(-4) })),
  applyLabel: (update: AppLabelUpdate) => {
    patchApp(set, get, update.packageName, { appName: update.label });
  },
}));

function patchApp(
  set: (fn: (state: AppsStore) => Partial<AppsStore>) => void,
  get: () => AppsStore,
  packageName: string,
  patch: Partial<InstalledApp>,
): void {
  set((state) => ({
    apps: state.apps.map((app) => (app.packageName === packageName ? { ...app, ...patch } : app)),
  }));

  const detail: InstalledApp | null = get().detail;
  if (detail?.packageName === packageName) {
    set((state) => ({ detail: { ...(state.detail as InstalledApp), ...patch } }));
  }
}

function asAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error) {
    const payload = error as { code: unknown; message?: unknown };

    return {
      code: typeof payload.code === "string" ? payload.code : "app_manager_error",
      message: typeof payload.message === "string" ? payload.message : "The operation failed.",
      details: error,
    };
  }

  if (typeof error === "object" && error !== null && "message" in error) {
    const message: unknown = (error as { message: unknown }).message;

    return {
      code: "app_manager_error",
      message: typeof message === "string" ? message : "The operation failed.",
      details: error,
    };
  }

  return { code: "app_manager_error", message: "The operation failed.", details: error };
}
