import { useRef, useState, type ReactElement } from "react";
import { CheckCircle2, Clock, Loader2, XCircle } from "lucide-react";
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
        className="relative flex h-7 w-7 items-center justify-center rounded text-muted-foreground hover:bg-muted"
        onClick={() => setOpen(!open)}
        type="button"
      >
        <Clock className="h-4 w-4" aria-hidden="true" />
        {pendingCount > 0 && (
          <span className="absolute -right-1 -top-1 flex h-4 min-w-[14px] items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-semibold text-destructive-foreground">
            {pendingCount}
          </span>
        )}
      </button>

      {open && (
        <>
          <div className="fixed inset-0 z-40" onClick={() => setOpen(false)} />
          <div
            ref={panelRef}
            className="absolute right-0 top-full z-50 mt-2 w-80 rounded-md border border-border bg-card shadow-lg"
          >
            <div className="border-b border-border px-3 py-2 text-xs font-medium text-muted-foreground">
              Operation Queue
            </div>
            {items.length === 0 ? (
              <div className="px-3 py-4 text-center text-sm text-muted-foreground">Queue is empty</div>
            ) : (
              <div className="max-h-72 divide-y divide-border overflow-auto">
                {items.map((item) => (
                  <div key={item.id} className="flex items-center gap-3 px-3 py-2.5 text-sm">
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
                        className="shrink-0 text-xs font-medium text-primary hover:underline"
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
