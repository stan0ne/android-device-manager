import { create } from "zustand";
import {
  clearAppCache,
  clearAppData,
  forceStopApp,
  setAppEnabled,
  uninstallApp,
} from "@/services/tauri-commands";
import { useNotificationStore } from "@/stores/notification-store";
import { useAppsStore } from "@/stores/apps-store";
import type { ActionQueueItem, AppAction, QueueStatus } from "@/types/apps";

type ActionQueueStore = {
  items: ActionQueueItem[];
  enqueue: (action: AppAction, packageName: string, appName: string) => void;
  retry: (id: string) => void;
  clearCompleted: () => void;
};

let nextId: number = 0;

export const useActionQueueStore = create<ActionQueueStore>((set, get) => ({
  items: [],

  enqueue: (action, packageName, appName) => {
    const item: ActionQueueItem = {
      id: `q_${nextId++}`,
      packageName,
      appName,
      action,
      status: "pending",
    };

    set((state) => ({
      items: [...state.items, item],
    }));

    void processQueue();
  },

  retry: (id) => {
    set((state) => ({
      items: state.items.map((item) =>
        item.id === id ? { ...item, status: "pending" as QueueStatus, error: undefined } : item,
      ),
    }));
    void processQueue();
  },

  clearCompleted: () => {
    set((state) => ({
      items: state.items.filter((i) => i.status !== "completed" && i.status !== "failed"),
    }));
  },
}));

async function processQueue(): Promise<void> {
  const { items } = useActionQueueStore.getState();
  const pending = items.find((i) => i.status === "pending");
  if (pending === undefined) return;

  useActionQueueStore.setState((state) => ({
    items: state.items.map((item) =>
      item.id === pending.id ? { ...item, status: "processing" } : item,
    ),
  }));

  const actionLabel = actionPastLabel(pending.action);

  try {
    switch (pending.action) {
      case "enable":
        await setAppEnabled(pending.packageName, true);
        patchApps(pending.packageName, { enabled: true });
        break;
      case "disable":
        await setAppEnabled(pending.packageName, false);
        patchApps(pending.packageName, { enabled: false });
        break;
      case "force_stop":
        await forceStopApp(pending.packageName);
        break;
      case "clear_cache":
        await clearAppCache(pending.packageName);
        break;
      case "clear_data":
        await clearAppData(pending.packageName);
        break;
      case "uninstall": {
        await uninstallApp(pending.packageName);
        const store = useAppsStore.getState();
        const apps = store.apps.filter((a) => a.packageName !== pending.packageName);
        useAppsStore.setState({
          apps,
          selectedPackage:
            store.selectedPackage === pending.packageName ? null : store.selectedPackage,
          detail: store.detail?.packageName === pending.packageName ? null : store.detail,
        });
        break;
      }
    }

    useActionQueueStore.setState((state) => ({
      items: state.items.map((item) =>
        item.id === pending.id
          ? { ...item, status: "completed" as QueueStatus, error: undefined }
          : item,
      ),
    }));

    useNotificationStore.getState().addNotification({
      packageName: pending.packageName,
      appName: pending.appName,
      message: `${pending.appName} ${actionLabel}`,
      level: "success",
    });
  } catch (error: unknown) {
    const message: string =
      typeof error === "object" && error !== null && "message" in error
        ? String((error as { message: unknown }).message)
        : "Operation failed";

    useActionQueueStore.setState((state) => ({
      items: state.items.map((item) =>
        item.id === pending.id
          ? { ...item, status: "failed" as QueueStatus, error: message }
          : item,
      ),
    }));

    useNotificationStore.getState().addNotification({
      packageName: pending.packageName,
      appName: pending.appName,
      message: `${pending.appName} ${actionLabel} failed: ${message}`,
      level: "error",
    });
  }

  // auto-clear completed/failed after 10s
  setTimeout(() => {
    useActionQueueStore.getState().clearCompleted();
  }, 10_000);

  // process next in queue
  void processQueue();
}

function patchApps(packageName: string, patch: Partial<{ enabled: boolean }>): void {
  const store = useAppsStore.getState();
  useAppsStore.setState({
    apps: store.apps.map((a) => (a.packageName === packageName ? { ...a, ...patch } : a)),
    detail:
      store.detail?.packageName === packageName
        ? { ...store.detail, ...patch }
        : store.detail,
  });
}

function actionPastLabel(action: AppAction): string {
  switch (action) {
    case "enable":
      return "enabled";
    case "disable":
      return "disabled";
    case "force_stop":
      return "stopped";
    case "clear_cache":
      return "cache cleared";
    case "clear_data":
      return "data cleared";
    case "uninstall":
      return "uninstalled";
  }
}
