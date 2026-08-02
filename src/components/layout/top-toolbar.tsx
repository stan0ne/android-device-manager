import { useEffect, useRef, useState, type FormEvent, type ReactElement } from "react";
import { CircleHelp, Moon, PlugZap, RefreshCw, RotateCcw, Sun, Wifi, WifiOff, X } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Tooltip } from "@/components/ui/tooltip";
import { ConnectDialog } from "@/components/common/connect-dialog";
import { DeviceSelector } from "@/components/common/device-selector";
import { NotificationBell } from "@/components/common/notification-bell";
import { useAdbStore } from "@/stores/adb-store";
import { useUiStore } from "@/stores/ui-store";
import { cn } from "@/utils/cn";
import type { AdbConnectionStatus, AdbState } from "@/types/adb";

type BadgeTone = "neutral" | "success" | "warning";

const statusLabels: Record<AdbConnectionStatus, string> = {
  adb_not_found: "ADB missing",
  no_device: "No device",
  connected: "Connected",
  unauthorized: "Unauthorized",
  offline: "Offline",
  multiple_devices: "Multiple devices",
};

function toneForStatus(status: AdbConnectionStatus | null): BadgeTone {
  if (status === "connected") return "success";
  if (status === "adb_not_found" || status === "unauthorized" || status === "offline") return "warning";
  return "neutral";
}

function labelForState(state: AdbState | null): string {
  if (state === null) return "ADB state is loading.";
  const executablePath: string = state.executable?.path ?? "ADB path not resolved";
  const versionLine: string = state.version?.versionLine ?? "version unavailable";
  return `${state.message} ${versionLine}. ${executablePath}`;
}

export function TopToolbar(): ReactElement {
  const theme: "light" | "dark" = useUiStore((state) => state.theme);
  const toggleTheme: () => void = useUiStore((state) => state.toggleTheme);
  const setAboutOpen: (open: boolean) => void = useUiStore((state) => state.setAboutOpen);
  const adbStatus = useAdbStore((state) => state.status);
  const adbState: AdbState | null = useAdbStore((state) => state.state);
  const adbError = useAdbStore((state) => state.error);
  const settings = useAdbStore((state) => state.settings);
  const refresh: () => Promise<void> = useAdbStore((state) => state.refresh);
  const reconnect: () => Promise<void> = useAdbStore((state) => state.reconnect);
  const setCustomPath: (path: string) => Promise<void> = useAdbStore((state) => state.setCustomPath);
  const clearCustomPath: () => Promise<void> = useAdbStore((state) => state.clearCustomPath);
  const [pathInput, setPathInput] = useState<string>("");
  const [connectOpen, setConnectOpen] = useState<boolean>(false);
  const isLoading: boolean = adbStatus === "loading";
  const status: AdbConnectionStatus | null = adbState?.status ?? null;
  const statusLabel: string = status === null ? "Checking ADB" : statusLabels[status];
  const description: string = adbError?.message ?? labelForState(adbState);
  const hasDevice: boolean = status === "connected";

  useEffect(() => {
    setPathInput(settings?.customAdbPath ?? "");
  }, [settings]);

  const hasAutoOpenedConnect = useRef<boolean>(false);

  useEffect(() => {
    if (hasAutoOpenedConnect.current) return;
    if (adbState === null) return;

    hasAutoOpenedConnect.current = true;
    if (adbState.status !== "connected" && adbState.status !== "multiple_devices") {
      setConnectOpen(true);
    }
  }, [adbState]);

  const submitPath = (event: FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    if (pathInput.trim().length === 0) return;
    void setCustomPath(pathInput.trim());
  };

  const isOnline: boolean = status === "connected";

  return (
    <header className="flex min-h-14 shrink-0 items-center justify-between gap-4 border-b border-border bg-card px-4 py-2">
      <div className="flex min-w-0 flex-1 items-center gap-3">
        <div
          className={cn(
            "flex h-7 w-7 items-center justify-center rounded-lg",
            isOnline ? "bg-secondary/10 text-secondary" : "bg-muted text-muted-foreground",
          )}
        >
          {isOnline ? <Wifi className="h-3.5 w-3.5" aria-hidden="true" /> : <WifiOff className="h-3.5 w-3.5" aria-hidden="true" />}
        </div>
        <Badge tone={toneForStatus(status)}>{isLoading ? "Checking" : statusLabel}</Badge>
        <span className="truncate text-sm text-muted-foreground">{description}</span>
      </div>
      <form className="hidden min-w-[360px] max-w-[520px] flex-1 items-center gap-2 lg:flex" onSubmit={submitPath}>
        <input
          aria-label="Custom ADB executable path"
          className="h-9 min-w-0 flex-1 rounded-lg border border-input bg-background px-3 text-sm outline-none transition-colors focus-visible:border-primary focus-visible:ring-1 focus-visible:ring-ring"
          onChange={(event) => setPathInput(event.target.value)}
          placeholder="Custom ADB path"
          type="text"
          value={pathInput}
        />
        <Button asChild={false} disabled={isLoading || pathInput.trim().length === 0} type="submit" variant="outline">
          <PlugZap className="h-4 w-4" aria-hidden="true" />
          <span>Set</span>
        </Button>
        <Button asChild={false} aria-label="Clear custom ADB path" disabled={isLoading} onClick={() => void clearCustomPath()} size="icon" type="button" variant="outline">
          <X className="h-4 w-4" aria-hidden="true" />
        </Button>
      </form>
      <div className="flex shrink-0 items-center gap-1">
        <DeviceSelector />
        <Tooltip content="Connect a device over USB or wireless ADB">
          <Button asChild={false} onClick={() => setConnectOpen(true)} size="icon" type="button" variant="outline">
            <PlugZap className="h-5 w-5" aria-hidden="true" />
          </Button>
        </Tooltip>
        <Tooltip content="Reconnect the current ADB device">
          <Button asChild={false} disabled={isLoading} onClick={() => void reconnect()} size="icon" type="button" variant="outline">
            <RotateCcw className="h-5 w-5" aria-hidden="true" />
          </Button>
        </Tooltip>
        <Tooltip content="Refresh ADB connection state">
          <Button asChild={false} disabled={isLoading} onClick={() => void refresh()} size="icon" type="button" variant="outline">
            <RefreshCw className="h-5 w-5" aria-hidden="true" />
          </Button>
        </Tooltip>
        <NotificationBell />
        <Tooltip content="About this app">
          <Button asChild={false} onClick={() => setAboutOpen(true)} size="icon" type="button" variant="outline">
            <CircleHelp className="h-5 w-5" aria-hidden="true" />
          </Button>
        </Tooltip>
        <Tooltip content="Switch between light and dark theme">
          <Button asChild={false} onClick={toggleTheme} size="icon" type="button" variant="outline">
            {theme === "dark" ? (
              <Sun className="h-5 w-5" aria-hidden="true" />
            ) : (
              <Moon className="h-5 w-5" aria-hidden="true" />
            )}
          </Button>
        </Tooltip>
      </div>
      <ConnectDialog hasDevice={hasDevice} onClose={() => setConnectOpen(false)} open={connectOpen} />
    </header>
  );
}
