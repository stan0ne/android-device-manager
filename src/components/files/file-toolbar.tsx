import { useRef, type ChangeEvent, type ReactElement } from "react";
import { FolderPlus, RefreshCw, Upload, FolderUp } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/utils/cn";

type FileToolbarProps = {
  currentPath: string;
  roots: string[];
  onNavigate: (path: string) => void;
  onUp: () => void;
  onRefresh: () => void;
  onCreateFolder: () => void;
  onUploadFiles: (files: FileList) => void;
  loading: boolean;
};

export function FileToolbar(props: FileToolbarProps): ReactElement {
  const fileInput = useRef<HTMLInputElement>(null);

  const handleFiles = (event: ChangeEvent<HTMLInputElement>) => {
    if (event.target.files && event.target.files.length > 0) {
      props.onUploadFiles(event.target.files);
    }
    event.target.value = "";
  };

  return (
    <div className="flex flex-wrap items-center gap-2 border-b border-border pb-4">
      <div className="flex min-w-0 flex-1 items-center gap-2 rounded-lg border border-border bg-background px-3 py-1.5 transition-colors focus-within:border-primary focus-within:ring-1 focus-within:ring-ring">
        <span className="text-xs font-medium text-muted-foreground">Address</span>
        <input
          aria-label="Address bar"
          className="min-w-0 flex-1 bg-transparent text-sm outline-none"
          defaultValue={props.currentPath}
          onKeyDown={(event) => {
            if (event.key === "Enter" && event.currentTarget.value.trim().length > 0) {
              props.onNavigate(event.currentTarget.value.trim());
            }
          }}
          type="text"
        />
      </div>

      <div className="flex items-center gap-1">
        {props.roots.map((root) => (
          <Button
            asChild={false}
            key={root}
            onClick={() => props.onNavigate(root)}
            size="icon"
            type="button"
            variant="outline"
            title={`Go to ${root}`}
          >
            <span className="text-xs">{root === "/" ? "Root" : root.split("/").pop()}</span>
          </Button>
        ))}
      </div>

      <Button asChild={false} aria-label="Go up" onClick={props.onUp} type="button" variant="outline" size="icon">
        <FolderUp className="h-4 w-4" aria-hidden="true" />
      </Button>
      <Button
        asChild={false}
        aria-label="Refresh"
        disabled={props.loading}
        onClick={props.onRefresh}
        type="button"
        variant="outline"
        size="icon"
      >
        <RefreshCw className={cn(props.loading ? "h-4 w-4 animate-spin" : "h-4 w-4")} aria-hidden="true" />
      </Button>
      <Button asChild={false} onClick={props.onCreateFolder} type="button" variant="secondary">
        <FolderPlus className="h-4 w-4" aria-hidden="true" />
        <span>New folder</span>
      </Button>
      <Button asChild={false} onClick={() => fileInput.current?.click()} type="button" variant="secondary">
        <Upload className="h-4 w-4" aria-hidden="true" />
        <span>Upload</span>
      </Button>
      <input
        accept="*/*"
        className="hidden"
        multiple
        onChange={handleFiles}
        ref={fileInput}
        type="file"
      />
    </div>
  );
}
