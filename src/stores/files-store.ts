import { create } from "zustand";
import {
  createDirectory,
  deletePath,
  downloadFile,
  getFileManagerState,
  listDirectory,
  uploadFile,
} from "@/services/tauri-commands";
import type { AppError } from "@/types/errors";
import type { FileContent, FileEntry, FileManagerState, FileNotify, FileProgress } from "@/types/files";

type FilesStoreStatus = "idle" | "loading" | "ready" | "error";

type FilesStore = {
  status: FilesStoreStatus;
  roots: string[];
  rootAvailable: boolean;
  currentPath: string;
  entries: FileEntry[];
  selectedPath: string | null;
  progress: FileProgress | null;
  notifications: FileNotify[];
  error: AppError | null;
  loadState: () => Promise<void>;
  navigate: (path: string) => Promise<void>;
  refresh: () => Promise<void>;
  createFolder: (name: string) => Promise<void>;
  deleteSelected: () => Promise<void>;
  upload: (filename: string, dataBase64: string) => Promise<void>;
  download: (path: string) => Promise<void>;
  select: (path: string | null) => void;
  setProgress: (progress: FileProgress | null) => void;
  pushNotification: (notification: Omit<FileNotify, "id">) => void;
  dismissNotification: (index: number) => void;
};

function base64ToBlob(base64: string, mimeType: string): Blob {
  const binary: string = atob(base64);
  const bytes: Uint8Array = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) {
    bytes[i] = binary.charCodeAt(i);
  }
  return new Blob([bytes], { type: mimeType });
}

function triggerDownload(content: FileContent): void {
  const blob: Blob = base64ToBlob(content.dataBase64, content.mimeType);
  const url: string = URL.createObjectURL(blob);
  const anchor: HTMLAnchorElement = document.createElement("a");
  anchor.href = url;
  anchor.download = content.name;
  document.body.appendChild(anchor);
  anchor.click();
  document.body.removeChild(anchor);
  URL.revokeObjectURL(url);
}

export const useFilesStore = create<FilesStore>((set, get) => ({
  status: "idle",
  roots: [],
  rootAvailable: false,
  currentPath: "/sdcard",
  entries: [],
  selectedPath: null,
  progress: null,
  notifications: [],
  error: null,
  loadState: async () => {
    set({ status: "loading", error: null });
    try {
      const state: FileManagerState = await getFileManagerState();
      const initialPath: string = state.roots[0] ?? "/sdcard";
      const entries: FileEntry[] = await listDirectory(initialPath);
      set({
        roots: state.roots,
        rootAvailable: state.rootAvailable,
        currentPath: initialPath,
        entries,
        status: "ready",
        error: null,
      });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  navigate: async (path: string) => {
    const previousPath: string = get().currentPath;
    set({ currentPath: path, selectedPath: null, status: "loading", error: null });
    try {
      const entries: FileEntry[] = await listDirectory(path);
      set({ entries, status: "ready", error: null });
    } catch (error: unknown) {
      set({ currentPath: previousPath, status: "error", error: asAppError(error) });
    }
  },
  refresh: async () => {
    const path: string = get().currentPath;
    set({ status: "loading", error: null });
    try {
      const entries: FileEntry[] = await listDirectory(path);
      set({ entries, status: "ready", error: null });
    } catch (error: unknown) {
      set({ status: "error", error: asAppError(error) });
    }
  },
  createFolder: async (name: string) => {
    const path: string = `${get().currentPath}/${name}`;
    try {
      await createDirectory(path);
      await get().refresh();
    } catch (error: unknown) {
      get().pushNotification({ level: "error", message: asAppError(error).message });
    }
  },
  deleteSelected: async () => {
    const path: string | null = get().selectedPath;
    if (path === null) {
      return;
    }
    try {
      await deletePath(path);
      set({ selectedPath: null });
      await get().refresh();
    } catch (error: unknown) {
      get().pushNotification({ level: "error", message: asAppError(error).message });
    }
  },
  upload: async (filename: string, dataBase64: string) => {
    try {
      await uploadFile(get().currentPath, filename, dataBase64);
      await get().refresh();
    } catch (error: unknown) {
      get().pushNotification({ level: "error", message: asAppError(error).message });
    }
  },
  download: async (path: string) => {
    try {
      const content: FileContent = await downloadFile(path);
      triggerDownload(content);
    } catch (error: unknown) {
      get().pushNotification({ level: "error", message: asAppError(error).message });
    }
  },
  select: (path: string | null) => set({ selectedPath: path }),
  setProgress: (progress: FileProgress | null) => set({ progress }),
  pushNotification: (notification: Omit<FileNotify, "id">) => {
    const notif: FileNotify = { id: Date.now() + Math.random(), ...notification };
    set((state) => ({ notifications: [...state.notifications, notif].slice(-4) }));
    if (notif.level !== "error") {
      setTimeout(() => {
        const current = get().notifications;
        if (current.some((n) => n.id === notif.id)) {
          set({ notifications: current.filter((n) => n.id !== notif.id) });
        }
      }, 4000);
    }
  },
  dismissNotification: (id: number) =>
    set((state) => ({ notifications: state.notifications.filter((n) => n.id !== id) })),
}));

function asAppError(error: unknown): AppError {
  if (typeof error === "object" && error !== null && "code" in error) {
    const payload = error as { code: unknown; message?: unknown };
    return {
      code: typeof payload.code === "string" ? payload.code : "file_manager_error",
      message: typeof payload.message === "string" ? payload.message : "The operation failed.",
      details: error,
    };
  }
  if (typeof error === "object" && error !== null && "message" in error) {
    const message: unknown = (error as { message: unknown }).message;
    return {
      code: "file_manager_error",
      message: typeof message === "string" ? message : "The operation failed.",
      details: error,
    };
  }
  return { code: "file_manager_error", message: "The operation failed.", details: error };
}
