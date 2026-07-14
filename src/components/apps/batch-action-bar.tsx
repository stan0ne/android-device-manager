import { type ReactElement } from "react";
import { Ban, Trash2, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { AppAction } from "@/types/apps";

type BatchActionBarProps = {
  count: number;
  onBatchAction: (action: AppAction) => void;
  onClear: () => void;
};

export function BatchActionBar(props: BatchActionBarProps): ReactElement | null {
  if (props.count === 0) return null;

  return (
    <div className="flex items-center gap-3 border-t border-border bg-card px-4 py-3 shadow-[0_-4px_12px_rgba(0,0,0,0.06)]">
      <button
        aria-label="Clear selection"
        className="flex h-7 w-7 items-center justify-center rounded-lg text-muted-foreground hover:bg-muted hover:text-foreground"
        onClick={props.onClear}
        type="button"
      >
        <X className="h-4 w-4" aria-hidden="true" />
      </button>
      <span className="text-sm font-medium tabular-nums">{props.count} selected</span>

      <div className="ml-auto flex items-center gap-2">
        <Button
          asChild={false}
          className="h-8 px-3 text-xs"
          onClick={() => props.onBatchAction("clear_cache")}
          type="button"
          variant="outline"
        >
          <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
          <span>Clear cache</span>
        </Button>
        <Button
          asChild={false}
          className="h-8 px-3 text-xs"
          onClick={() => props.onBatchAction("disable")}
          type="button"
          variant="outline"
        >
          <Ban className="h-3.5 w-3.5" aria-hidden="true" />
          <span>Disable</span>
        </Button>
        <Button
          asChild={false}
          className="h-8 px-3 text-xs bg-destructive text-destructive-foreground hover:opacity-90"
          onClick={() => props.onBatchAction("uninstall")}
          type="button"
          variant="default"
        >
          <Trash2 className="h-4 w-4" aria-hidden="true" />
          <span>Uninstall</span>
        </Button>
      </div>
    </div>
  );
}
