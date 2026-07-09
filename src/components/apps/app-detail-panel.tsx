import { useState, type ReactElement } from "react";
import { Ban, Download, Trash2, Zap } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingView } from "@/components/common/loading-view";

import type { AppAction, InstalledApp } from "@/types/apps";

type AppDetailPanelProps = {
  app: InstalledApp | null;
  loading: boolean;
  onAction: (action: AppAction) => void;
  onClose: () => void;
};

export function AppDetailPanel(props: AppDetailPanelProps): ReactElement {
  const [confirmAction, setConfirmAction] = useState<AppAction | null>(null);

  if (props.loading) {
    return (
      <div className="w-96 shrink-0 border-l border-border bg-card p-4">
        <LoadingView label="Loading application details..." />
      </div>
    );
  }

  if (props.app === null) {
    return (
      <div className="flex w-96 shrink-0 items-center justify-center border-l border-border bg-card p-4 text-center text-sm text-muted-foreground">
        Select an application to view its details.
      </div>
    );
  }

  const app: InstalledApp = props.app;

  return (
    <aside className="flex w-96 shrink-0 flex-col border-l border-border bg-card">
      <header className="flex items-start gap-3 border-b border-border p-4">
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-base font-semibold">{app.appName || app.packageName}</h2>
          <p className="truncate text-xs text-muted-foreground">{app.packageName}</p>
        </div>
        <Button asChild={false} aria-label="Close details" onClick={props.onClose} size="icon" type="button" variant="ghost">
          <span className="text-lg leading-none">×</span>
        </Button>
      </header>

      <div className="min-h-0 flex-1 overflow-auto p-4">
        <div className="flex gap-2">
          <Badge tone={app.appType === "system" ? "neutral" : "success"}>
            {app.appType === "system" ? "System" : "User"}
          </Badge>
          <Badge tone={app.enabled ? "success" : "warning"}>
            {app.enabled ? "Enabled" : "Disabled"}
          </Badge>
        </div>

      </div>

      <footer className="space-y-2 border-t border-border p-4">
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
            onClick={() => props.onAction("enable")}
          />
        )}
        <div className="grid grid-cols-2 gap-2">
          <ActionButton
            action="force_stop"
            icon={<Zap className="h-4 w-4" aria-hidden="true" />}
            label="Force stop"
            onClick={() => props.onAction("force_stop")}
          />
          <ActionButton
            action="clear_cache"
            icon={<Trash2 className="h-4 w-4" aria-hidden="true" />}
            label="Clear cache"
            onClick={() => props.onAction("clear_cache")}
          />
        </div>
        <ActionButton
          action="reinstall"
          icon={<Download className="h-4 w-4" aria-hidden="true" />}
          label="Reinstall existing package"
          onClick={() => setConfirmAction("reinstall")}
        />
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
        destructive={confirmAction === "uninstall" || confirmAction === "disable"}
        confirmLabel={confirmLabel(confirmAction)}
        onCancel={() => setConfirmAction(null)}
        onConfirm={() => {
          if (confirmAction !== null) {
            props.onAction(confirmAction);
          }
          setConfirmAction(null);
        }}
        open={confirmAction !== null}
        title={confirmTitle(confirmAction)}
      />
    </aside>
  );
}

function ActionButton(props: {
  action: AppAction;
  icon: ReactElement;
  label: string;
  destructive?: boolean;
  onClick: () => void;
}): ReactElement {
  return (
    <Button
      asChild={false}
      className={props.destructive ? "w-full bg-destructive text-destructive-foreground hover:opacity-90" : "w-full"}
      onClick={props.onClick}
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
    case "reinstall":
      return "Reinstall application?";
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
    case "reinstall":
      return "The existing APK will be pulled from the device and reinstalled, keeping its data.";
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
    case "reinstall":
      return "Reinstall";
    default:
      return "Confirm";
  }
}
