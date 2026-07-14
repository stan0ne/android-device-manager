import type { ReactElement } from "react";
import { CheckCircle2, Info, X, XCircle } from "lucide-react";
import { useFilesStore } from "@/stores/files-store";
import { cn } from "@/utils/cn";

export function FileToaster(): ReactElement | null {
  const notifications = useFilesStore((state) => state.notifications);
  const dismiss = useFilesStore((state) => state.dismissNotification);

  if (notifications.length === 0) {
    return null;
  }

  return (
    <div className="pointer-events-none fixed bottom-4 right-4 z-50 flex w-80 flex-col gap-2">
      {notifications.map((notification) => (
        <div
          className="pointer-events-auto flex items-start gap-3 rounded-xl border border-border bg-card p-4 text-sm shadow-xl"
          key={notification.id}
          role="status"
        >
          <span className={cn("mt-0.5 shrink-0", toneClass(notification.level))}>
            {notification.level === "error" ? (
              <XCircle className="h-4 w-4" aria-hidden="true" />
            ) : notification.level === "success" ? (
              <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
            ) : (
              <Info className="h-4 w-4" aria-hidden="true" />
            )}
          </span>
          <p className="min-w-0 flex-1 text-card-foreground">{notification.message}</p>
          <button
            aria-label="Dismiss notification"
            className="shrink-0 rounded-md p-1 text-muted-foreground hover:bg-muted hover:text-foreground"
            onClick={() => dismiss(notification.id)}
            type="button"
          >
            <X className="h-3.5 w-3.5" aria-hidden="true" />
          </button>
        </div>
      ))}
    </div>
  );
}

function toneClass(level: string): string {
  if (level === "error") return "text-destructive";
  if (level === "success") return "text-secondary";
  return "text-primary";
}
