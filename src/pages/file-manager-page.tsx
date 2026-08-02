import { useEffect, useRef, useState, type DragEvent, type ReactElement } from "react";
import { ArrowLeft, FolderOpen, ShieldOff } from "lucide-react";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorView } from "@/components/common/error-view";
import { LoadingView } from "@/components/common/loading-view";
import { FileBreadcrumb } from "@/components/files/file-breadcrumb";
import { FileProgressBar } from "@/components/files/file-progress-bar";
import { FileTable } from "@/components/files/file-table";
import { FileToaster } from "@/components/files/file-toaster";
import { FileToolbar } from "@/components/files/file-toolbar";
import { useFilesStore } from "@/stores/files-store";
import { useAdbStore } from "@/stores/adb-store";
import { onFileNotify, onFileProgress } from "@/services/tauri-commands";

function readFileAsBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader: FileReader = new FileReader();
    reader.onload = () => {
      const result: string = typeof reader.result === "string" ? reader.result : "";
      const commaIndex: number = result.indexOf(",");
      resolve(commaIndex >= 0 ? result.slice(commaIndex + 1) : result);
    };
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
}

export function FileManagerPage(): ReactElement {
  const status = useFilesStore((state) => state.status);
  const roots = useFilesStore((state) => state.roots);
  const currentPath = useFilesStore((state) => state.currentPath);
  const entries = useFilesStore((state) => state.entries);
  const selectedPath = useFilesStore((state) => state.selectedPath);
  const progress = useFilesStore((state) => state.progress);
  const error = useFilesStore((state) => state.error);
  const loadState = useFilesStore((state) => state.loadState);
  const navigate = useFilesStore((state) => state.navigate);
  const refresh = useFilesStore((state) => state.refresh);
  const createFolder = useFilesStore((state) => state.createFolder);
  const deleteSelected = useFilesStore((state) => state.deleteSelected);
  const upload = useFilesStore((state) => state.upload);
  const download = useFilesStore((state) => state.download);
  const select = useFilesStore((state) => state.select);
  const setProgress = useFilesStore((state) => state.setProgress);

  const adbState = useAdbStore((state) => state.state);
  const connected: boolean = adbState?.status === "connected";

  const prevConnected = useRef<boolean>(connected);

  useEffect(() => {
    if (prevConnected.current !== connected) {
      prevConnected.current = connected;
      void loadState();
    }
  }, [connected, loadState]);

  const [confirmOpen, setConfirmOpen] = useState<boolean>(false);
  const [newFolderName, setNewFolderName] = useState<string>("");
  const [showNewFolder, setShowNewFolder] = useState<boolean>(false);
  const dragDepth = useRef<number>(0);

  useEffect(() => {
    if (status === "idle") {
      void loadState();
    }
  }, [loadState, status]);

  useEffect(() => {
    let active = true;
    let unsubscribers: Array<() => void> = [];

    void (async () => {
      const unlistenProgress = await onFileProgress((event) => useFilesStore.getState().setProgress(event));
      const unlistenNotify = await onFileNotify((event) => useFilesStore.getState().pushNotification(event));

      if (active) {
        unsubscribers = [unlistenProgress, unlistenNotify];
      } else {
        unlistenProgress();
        unlistenNotify();
      }
    })();

    return () => {
      active = false;
      unsubscribers.forEach((unsubscribe) => unsubscribe());
    };
  }, []);

  const uploadFiles = async (files: FileList) => {
    for (let i = 0; i < files.length; i += 1) {
      const file: File = files[i];
      const base64: string = await readFileAsBase64(file);
      await upload(file.name, base64);
    }
  };

  const handleDrop = async (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    dragDepth.current = 0;
    if (event.dataTransfer?.files && event.dataTransfer.files.length > 0) {
      await uploadFiles(event.dataTransfer.files);
    }
  };

  const parentPath = (): string => {
    if (currentPath === "/") {
      return "/";
    }
    const trimmed: string = currentPath.replace(/\/$/, "");
    const index: number = trimmed.lastIndexOf("/");
    return index <= 0 ? "/" : trimmed.slice(0, index);
  };

  if (status === "loading" || status === "idle") {
    return <LoadingView label="Loading file manager..." />;
  }

  if (!connected) {
    return (
      <EmptyState
        description="Connect an Android device over ADB to browse and transfer files."
        icon={<FolderOpen className="h-6 w-6" aria-hidden="true" />}
        title="No Android device connected"
      />
    );
  }

  if (status === "error") {
    if (!connected) {
      return (
        <EmptyState
          description="Connect an Android device over ADB to browse and transfer files."
          icon={<FolderOpen className="h-6 w-6" aria-hidden="true" />}
          title="No Android device connected"
        />
      );
    }
  }

  return (
    <div
      className="h-full overflow-auto p-6"
      onDragLeave={() => {
        dragDepth.current -= 1;
      }}
      onDragOver={(event) => {
        event.preventDefault();
        dragDepth.current += 1;
      }}
      onDrop={handleDrop}
    >
      {status === "error" && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
          <div className="flex w-full max-w-sm flex-col items-center gap-5 rounded-xl border border-border bg-card p-6 text-center shadow-2xl">
            <div className="flex h-14 w-14 items-center justify-center rounded-2xl bg-destructive/10 text-destructive">
              <ShieldOff className="h-7 w-7" aria-hidden="true" />
            </div>
            <div>
              <h2 className="text-base font-semibold">File manager unavailable</h2>
              <p className="mt-2 text-sm text-muted-foreground">
                {error?.message ?? "The file manager could not be loaded."}
              </p>
            </div>
            <button
              className="flex items-center gap-2 rounded-lg border border-border bg-card px-5 py-2.5 text-sm font-medium text-foreground transition-colors hover:bg-muted"
              onClick={() => void navigate(currentPath)}
              type="button"
            >
              <ArrowLeft className="h-4 w-4" aria-hidden="true" />
              <span>Back</span>
            </button>
          </div>
        </div>
      )}
      <div className="flex flex-col gap-3">
        <FileToolbar
          currentPath={currentPath}
          loading={progress !== null && !progress.done}
          onNavigate={(path) => void navigate(path)}
          onRefresh={() => void refresh()}
          onUp={() => void navigate(parentPath())}
          onCreateFolder={() => setShowNewFolder(true)}
          onUploadFiles={(files) => void uploadFiles(files)}
          roots={roots}
        />

        <FileBreadcrumb onNavigate={(path) => void navigate(path)} path={currentPath} />

        <FileProgressBar progress={progress} />

        <FileTable
          entries={entries}
          onDelete={(path) => {
            select(path);
            setConfirmOpen(true);
          }}
          onDownload={(path) => void download(path)}
          onOpen={(path) => void navigate(path)}
          onSelect={select}
          selectedPath={selectedPath}
        />
      </div>

      {showNewFolder && (
        <ConfirmDialog
          cancelLabel="Cancel"
          confirmLabel="Create"
          description="Enter a name for the new folder."
          onCancel={() => {
            setShowNewFolder(false);
            setNewFolderName("");
          }}
          onConfirm={() => {
            const name: string = newFolderName.trim();
            setShowNewFolder(false);
            setNewFolderName("");
            if (name.length > 0) {
              void createFolder(name);
            }
          }}
          open
          title="New folder"
        >
          <input
            aria-label="New folder name"
            autoFocus
            className="mt-3 h-9 w-full rounded-md border border-input bg-background px-3 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
            onChange={(event) => setNewFolderName(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                const name: string = newFolderName.trim();
                setShowNewFolder(false);
                setNewFolderName("");
                if (name.length > 0) {
                  void createFolder(name);
                }
              }
            }}
            placeholder="folder-name"
            type="text"
            value={newFolderName}
          />
        </ConfirmDialog>
      )}

      <ConfirmDialog
        confirmLabel="Delete"
        destructive
        description="This will permanently delete the selected file or folder from the device."
        onCancel={() => setConfirmOpen(false)}
        onConfirm={() => {
          setConfirmOpen(false);
          void deleteSelected();
        }}
        open={confirmOpen}
        title="Delete item?"
      />

      <FileToaster />
    </div>
  );
}
