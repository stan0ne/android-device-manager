import { useRef, useState, type ReactElement } from "react";
import { CheckCircle2, Clock, Loader2, ListTodo, XCircle } from "lucide-react";
import { useActionQueueStore } from "@/stores/action-queue-store";
import { cn } from "@/utils/cn";
import { prettyPackageName } from "@/utils/formatting";
import type { ActionQueueItem, QueueStatus } from "@/types/apps";

export function QueueIndicator(): ReactElement | null {
  const items: ActionQueueItem[] = useActionQueueStore((state) => state.items);
  const retry: (id: string) => void = useActionQueueStore((state) => state.retry);
  const [open, setOpen] = useState<boolean>(false);
  const panelRef = useRef<HTMLDivElement>(null);

  if (items.length === 0) return null;

  const pendingCount: number = items.filter((i) => i.status === "pending" || i.status === "processing").length;

  return (
    <div className="relative">
      <button
        aria-label={`${pendingCount} pending operations`}
        className={cn(
          "relative flex h-7 w-7 items-center justify-center rounded-lg transition-colors",
          open ? "bg-muted text-foreground" : "text-muted-foreground hover:bg-muted hover:text-foreground",
        )}
        onClick={() => setOpen(!open)}
        type="button"
      >
        <ListTodo className="h-4 w-4" aria-hidden="true" />
        {pendingCount > 0 && (
          <span className="absolute -right-1.5 -top-1.5 flex h-4 min-w-[16px] items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-semibold text-destructive-foreground">
            {pendingCount}
          </span>
        )}
      </button>

      {open && (
        <>
          <div className="fixed inset-0 z-40" onClick={() => setOpen(false)} />
          <div
            ref={panelRef}
            className="absolute right-0 top-full z-50 mt-2 w-80 overflow-hidden rounded-xl border border-border bg-card shadow-xl"
          >
            <div className="flex items-center justify-between border-b border-border px-4 py-2.5">
              <span className="text-xs font-semibold text-muted-foreground">Operation Queue</span>
              {items.length > 0 && (
                <span className="text-xs text-muted-foreground">{items.length} items</span>
              )}
            </div>
            {items.length === 0 ? (
              <div className="px-3 py-6 text-center text-sm text-muted-foreground">Queue is empty</div>
            ) : (
              <div className="max-h-72 divide-y divide-border overflow-auto">
                {items.map((item) => (
                  <div key={item.id} className="flex items-center gap-3 px-4 py-2.5 text-sm transition-colors hover:bg-muted/30">
                    <StatusIcon status={item.status} />
                    <div className="min-w-0 flex-1">
                      <p className="truncate font-medium">{item.appName !== item.packageName ? item.appName : prettyPackageName(item.packageName)}</p>
                      <p className="truncate text-xs text-muted-foreground">{actionLabel(item.action)}</p>
                      {item.status === "failed" && item.error && (
                        <p className="mt-0.5 truncate text-xs text-destructive">{item.error}</p>
                      )}
                    </div>
                    {item.status === "failed" && (
                      <button
                        className="shrink-0 rounded-md px-2 py-1 text-xs font-medium text-primary hover:bg-primary/10"
                        onClick={() => retry(item.id)}
                        type="button"
                      >
                        Retry
                      </button>
                    )}
                  </div>
                ))}
              </div>
            )}
          </div>
        </>
      )}
    </div>
  );
}

function StatusIcon(props: { status: QueueStatus }): ReactElement {
  switch (props.status) {
    case "pending":
      return <Clock className="h-4 w-4 shrink-0 text-muted-foreground" aria-hidden="true" />;
    case "processing":
      return <Loader2 className="h-4 w-4 shrink-0 animate-spin text-primary" aria-hidden="true" />;
    case "completed":
      return <CheckCircle2 className="h-4 w-4 shrink-0 text-secondary" aria-hidden="true" />;
    case "failed":
      return <XCircle className="h-4 w-4 shrink-0 text-destructive" aria-hidden="true" />;
  }
}

function actionLabel(action: string): string {
  switch (action) {
    case "enable": return "Enabling…";
    case "disable": return "Disabling…";
    case "force_stop": return "Force stopping…";
    case "clear_cache": return "Clearing cache…";
    case "uninstall": return "Uninstalling…";
    case "reinstall": return "Reinstalling…";
    default: return action;
  }
}
