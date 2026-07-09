import type { ReactElement } from "react";
import { Download, File as FileIcon, Folder, Trash2 } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/utils/cn";
import { formatBytes } from "@/utils/formatting";
import type { FileEntry } from "@/types/files";

type FileTableProps = {
  entries: FileEntry[];
  selectedPath: string | null;
  onSelect: (path: string) => void;
  onOpen: (path: string) => void;
  onDownload: (path: string) => void;
  onDelete: (path: string) => void;
};

export function FileTable(props: FileTableProps): ReactElement {
  if (props.entries.length === 0) {
    return (
      <div className="flex min-h-40 items-center justify-center text-sm text-muted-foreground">
        This folder is empty.
      </div>
    );
  }

  return (
    <div className="min-h-0 flex-1 overflow-auto rounded-md border border-border">
      <table className="w-full border-collapse text-sm">
        <thead className="sticky top-0 z-10 bg-card">
          <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
            <th className="px-3 py-2 font-medium">Name</th>
            <th className="px-3 py-2 font-medium">Size</th>
            <th className="px-3 py-2 font-medium">Permissions</th>
            <th className="px-3 py-2 font-medium" />
          </tr>
        </thead>
        <tbody>
          {props.entries.map((entry) => (
            <tr
              className={cn(
                "cursor-pointer border-b border-border/60 transition-colors hover:bg-muted/60",
                props.selectedPath === entry.path && "bg-muted",
              )}
              key={entry.path}
              onClick={() => props.onSelect(entry.path)}
              onDoubleClick={() => entry.isDir && props.onOpen(entry.path)}
            >
              <td className="px-3 py-2">
                <div className="flex items-center gap-3">
                  {entry.isDir ? (
                    <Folder className="h-4 w-4 shrink-0 text-primary" aria-hidden="true" />
                  ) : (
                    <FileIcon className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden="true" />
                  )}
                  <span className="truncate">
                    {entry.name}
                    {entry.isSymlink && <span className="ml-1 text-xs text-muted-foreground">(link)</span>}
                  </span>
                </div>
              </td>
              <td className="px-3 py-2 text-muted-foreground">
                {entry.isDir ? "—" : formatBytes(entry.size)}
              </td>
              <td className="px-3 py-2 font-mono text-xs text-muted-foreground">{entry.permissions}</td>
              <td className="px-3 py-2">
                <div className="flex justify-end gap-1">
                  {!entry.isDir && (
                    <button
                      aria-label={`Download ${entry.name}`}
                      className="rounded p-1.5 text-muted-foreground hover:bg-muted hover:text-foreground"
                      onClick={(event) => {
                        event.stopPropagation();
                        props.onDownload(entry.path);
                      }}
                      type="button"
                    >
                      <Download className="h-4 w-4" aria-hidden="true" />
                    </button>
                  )}
                  <button
                    aria-label={`Delete ${entry.name}`}
                    className="rounded p-1.5 text-muted-foreground hover:bg-destructive hover:text-destructive-foreground"
                    onClick={(event) => {
                      event.stopPropagation();
                      props.onDelete(entry.path);
                    }}
                    type="button"
                  >
                    <Trash2 className="h-4 w-4" aria-hidden="true" />
                  </button>
                </div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
