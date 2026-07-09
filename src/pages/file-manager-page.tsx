import { useEffect, useRef, useState, type DragEvent, type ReactElement } from "react";
import { FolderOpen } from "lucide-react";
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

  const [confirmOpen, setConfirmOpen] = useState<boolean>(false);
  const [newFolderName, setNewFolderName] = useState<string>("");
  const [showNewFolder, setShowNewFolder] = useState<boolean>(false);
  const dragDepth = useRef<number>(0);

  useEffect(() => {
    if (status !== "ready") {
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

    return <ErrorView message={error?.message ?? "The file manager could not be loaded."} title="File manager unavailable" />;
  }

  return (
    <div
      className="flex h-[calc(100vh-3rem)] flex-col"
      onDragLeave={() => {
        dragDepth.current -= 1;
      }}
      onDragOver={(event) => {
        event.preventDefault();
        dragDepth.current += 1;
      }}
      onDrop={handleDrop}
    >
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

      <div className="mt-3">
        <FileBreadcrumb onNavigate={(path) => void navigate(path)} path={currentPath} />
      </div>

      <div className="mt-2">
        <FileProgressBar progress={progress} />
      </div>

      <div className="mt-2 flex min-h-0 flex-1 gap-2">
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
