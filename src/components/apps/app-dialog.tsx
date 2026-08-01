import { useState, type ReactElement } from "react";
import { Ban, Eraser, Trash2, Zap, Smartphone, X } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { useActionQueueStore } from "@/stores/action-queue-store";
import { useAdbStore } from "@/stores/adb-store";
import { prettyPackageName } from "@/utils/formatting";
import type { AppAction, InstalledApp } from "@/types/apps";

type AppDialogProps = {
  app: InstalledApp | null;
  onClose: () => void;
  onAction?: (action: AppAction) => void;
};

export function AppDialog(props: AppDialogProps): ReactElement | null {
  const [confirmAction, setConfirmAction] = useState<AppAction | null>(null);
  const enqueue = useActionQueueStore((state) => state.enqueue);
  const capabilities = useAdbStore((state) => state.capabilities);

  if (props.app === null) {
    return null;
  }

  const app: InstalledApp = props.app;

  // `pm clear --cache-only` is not available on every ROM (Faz 2). The action
  // stays clickable so the real result (success or the device's actual error)
  // is shown; the capability only adds a hint when the shell user is expected
  // to be blocked without root.
  const cacheClearHint =
    capabilities !== null &&
    !capabilities.supportsCacheOnlyClear &&
    !capabilities.rootAvailable
      ? `Cache clearing may be blocked on this device: Android ${capabilities.androidRelease} (API ${capabilities.apiLevel}) does not allow the shell user to run "pm clear" (CLEAR_APP_USER_DATA permission), and there is no root access.`
      : undefined;

  function runAction(action: AppAction): void {
    enqueue(action, app.packageName, app.appName);
    props.onClose();
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4" role="dialog" aria-modal="true">
      <div className="flex w-full max-w-sm flex-col overflow-hidden rounded-xl border border-border bg-card shadow-2xl">
        <header className="flex items-start gap-4 border-b border-border bg-gradient-to-r from-emerald-500/5 to-transparent p-5">
          <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl bg-emerald-100 text-emerald-600 dark:bg-emerald-950 dark:text-emerald-400">
            <Smartphone className="h-6 w-6" aria-hidden="true" />
          </div>
          <div className="min-w-0 flex-1">
            <h2 className="truncate text-base font-semibold">{app.appName !== app.packageName ? app.appName : prettyPackageName(app.packageName)}</h2>
            <p className="mt-0.5 truncate text-xs text-muted-foreground">{app.packageName}</p>
            <div className="mt-2 flex gap-2">
              <Badge tone={app.appType === "system" ? "neutral" : "success"}>
                {app.appType === "system" ? "System" : "User"}
              </Badge>
              <Badge tone={app.enabled ? "success" : "warning"}>
                {app.enabled ? "Enabled" : "Disabled"}
              </Badge>
            </div>
          </div>
          <button
            aria-label="Close"
            className="flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground"
            onClick={props.onClose}
            type="button"
          >
            <X className="h-4 w-4" aria-hidden="true" />
          </button>
        </header>

        <footer className="space-y-2 p-5">
          {app.enabled ? (
            <ActionButton
              action="disable"
              icon={<Ban className="h-4 w-4" aria-hidden="true" />}
              label="Disable"
              onClick={() => setConfirmAction("disable")}
            />
          ) : (
            <ActionButton
              action="enable"
              icon={<Zap className="h-4 w-4" aria-hidden="true" />}
              label="Enable"
              onClick={() => runAction("enable")}
            />
          )}
          <div className="flex flex-col gap-2">
            <ActionButton
              action="force_stop"
              icon={<Zap className="h-4 w-4" aria-hidden="true" />}
              label="Force stop"
              onClick={() => runAction("force_stop")}
            />
            <div className="grid grid-cols-2 gap-2">
              <ActionButton
                action="clear_cache"
                destructive
                hint={cacheClearHint}
                icon={<Eraser className="h-4 w-4" aria-hidden="true" />}
                label="Clear cache"
                onClick={() => runAction("clear_cache")}
              />
              <ActionButton
                action="clear_data"
                destructive
                icon={<Trash2 className="h-4 w-4" aria-hidden="true" />}
                label="Clear data"
                onClick={() => setConfirmAction("clear_data")}
              />
            </div>
          </div>
          <ActionButton
            action="uninstall"
            destructive
            icon={<Trash2 className="h-4 w-4" aria-hidden="true" />}
            label="Uninstall for current user"
            onClick={() => setConfirmAction("uninstall")}
          />
        </footer>

        <ConfirmDialog
          cancelLabel="Cancel"
          description={confirmDescription(confirmAction)}
          destructive={confirmAction === "uninstall" || confirmAction === "disable" || confirmAction === "clear_data"}
          confirmLabel={confirmLabel(confirmAction)}
          onCancel={() => setConfirmAction(null)}
          onConfirm={() => {
            if (confirmAction !== null) {
              runAction(confirmAction);
            }
            setConfirmAction(null);
          }}
          open={confirmAction !== null}
          title={confirmTitle(confirmAction)}
        />
      </div>
    </div>
  );
}

function ActionButton(props: {
  action: AppAction;
  icon: ReactElement;
  label: string;
  destructive?: boolean;
  disabled?: boolean;
  hint?: string;
  onClick: () => void;
}): ReactElement {
  return (
    <Button
      asChild={false}
      className={props.destructive ? "w-full bg-destructive text-destructive-foreground hover:opacity-90" : "w-full"}
      disabled={props.disabled}
      onClick={props.onClick}
      title={props.hint}
      type="button"
      variant={props.destructive ? "default" : "secondary"}
    >
      {props.icon}
      <span>{props.label}</span>
    </Button>
  );
}

function confirmTitle(action: AppAction | null): string {
  switch (action) {
    case "disable":
      return "Disable application?";
    case "uninstall":
      return "Uninstall application?";
    case "clear_data":
      return "Clear all data?";
    default:
      return "Confirm";
  }
}

function confirmDescription(action: AppAction | null): string {
  switch (action) {
    case "disable":
      return "The application will be disabled and its launcher icon hidden until re-enabled.";
    case "uninstall":
      return "The application will be uninstalled for the current user. This cannot be undone from this panel.";
    case "clear_data":
      return "All app data, accounts, login sessions, and local storage will be permanently deleted. Cache will also be cleared. This cannot be undone.";
    default:
      return "";
  }
}

function confirmLabel(action: AppAction | null): string {
  switch (action) {
    case "disable":
      return "Disable";
    case "uninstall":
      return "Uninstall";
    case "clear_data":
      return "Clear data";
    default:
      return "Confirm";
  }
}
