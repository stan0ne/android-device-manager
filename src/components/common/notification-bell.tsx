import { useState, type ReactElement } from "react";
import { Bell, CheckCircle2, Info, X, XCircle } from "lucide-react";
import { Tooltip } from "@/components/ui/tooltip";
import { useNotificationStore } from "@/stores/notification-store";
import { cn } from "@/utils/cn";
import type { NotificationItem } from "@/types/apps";

export function NotificationBell(): ReactElement {
  const items: NotificationItem[] = useNotificationStore((state) => state.items);
  const unreadCount: number = useNotificationStore((state) => state.unreadCount);
  const markAllRead: () => void = useNotificationStore((state) => state.markAllRead);
  const dismiss: (id: string) => void = useNotificationStore((state) => state.dismiss);
  const [open, setOpen] = useState<boolean>(false);

  return (
    <div className="relative">
      <Tooltip content="Notifications">
        <button
          aria-label={`${unreadCount} unread notifications`}
          aria-expanded={open}
          className={cn(
            "relative flex h-9 w-9 items-center justify-center rounded-lg transition-colors",
            open ? "bg-muted text-foreground" : "text-muted-foreground hover:bg-muted hover:text-foreground",
          )}
          onClick={() => {
            setOpen(!open);
            if (!open) markAllRead();
          }}
          type="button"
        >
          <Bell className="h-5 w-5" aria-hidden="true" />
          {unreadCount > 0 && (
            <span className="absolute -right-0.5 -top-0.5 flex h-4 min-w-[16px] items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-semibold text-destructive-foreground">
              {unreadCount > 9 ? "9+" : unreadCount}
            </span>
          )}
        </button>
      </Tooltip>

      {open && (
        <>
          <div className="fixed inset-0 z-40" onClick={() => setOpen(false)} />
          <div className="absolute right-0 top-full z-50 mt-2 w-80 overflow-hidden rounded-xl border border-border bg-card shadow-xl">
            <div className="flex items-center justify-between border-b border-border px-4 py-2.5">
              <span className="text-xs font-semibold text-muted-foreground">Notifications</span>
              {items.length > 0 && (
                <button
                  className="text-xs text-muted-foreground hover:text-foreground"
                  onClick={() => useNotificationStore.getState().clearAll()}
                  type="button"
                >
                  Clear all
                </button>
              )}
            </div>
            {items.length === 0 ? (
              <div className="px-3 py-6 text-center text-sm text-muted-foreground">No notifications</div>
            ) : (
              <div className="max-h-72 divide-y divide-border overflow-auto">
                {items.map((n) => (
                  <div key={n.id} className="flex items-start gap-3 px-4 py-2.5 transition-colors hover:bg-muted/30">
                    <span className={cn("mt-0.5 shrink-0", toneClass(n.level))}>
                      {n.level === "error" ? (
                        <XCircle className="h-4 w-4" aria-hidden="true" />
                      ) : n.level === "success" ? (
                        <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
                      ) : (
                        <Info className="h-4 w-4" aria-hidden="true" />
                      )}
                    </span>
                    <p className="min-w-0 flex-1 text-sm">{n.message}</p>
                    <button
                      aria-label="Dismiss"
                      className="shrink-0 rounded-md p-1 text-muted-foreground hover:bg-muted hover:text-foreground"
                      onClick={() => dismiss(n.id)}
                      type="button"
                    >
                      <X className="h-3.5 w-3.5" aria-hidden="true" />
                    </button>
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

function toneClass(level: string): string {
  if (level === "error") return "text-destructive";
  if (level === "success") return "text-secondary";
  return "text-primary";
}
