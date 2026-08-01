import { useEffect, type ReactElement } from "react";
import { AlertTriangle, Smartphone } from "lucide-react";
import { DeviceOverview } from "@/components/dashboard/device-overview";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorView } from "@/components/common/error-view";
import { LoadingView } from "@/components/common/loading-view";
import { useAdbStore } from "@/stores/adb-store";
import { useDashboardStore } from "@/stores/dashboard-store";
import type { DeviceCapabilities } from "@/types/device-capabilities";
import type { DashboardState } from "@/types/dashboard";

export function DashboardPage(): ReactElement {
  const status = useDashboardStore((state) => state.status);
  const dashboardState: DashboardState | null = useDashboardStore((state) => state.state);
  const error = useDashboardStore((state) => state.error);
  const load: () => Promise<void> = useDashboardStore((state) => state.load);
  const capabilities: DeviceCapabilities | null = useAdbStore((state) => state.capabilities);

  useEffect(() => {
    if (status !== "ready") {
      void load();
    }
  }, [load, status]);

  if (status === "loading" || status === "idle") {
    return (
      <div className="h-full overflow-auto p-6">
        <LoadingView label="Loading dashboard summary..." />
      </div>
    );
  }

  if (error !== null) {
    return (
      <div className="h-full overflow-auto p-6">
        <ErrorView message={error.message} title="Dashboard could not be loaded" />
      </div>
    );
  }

  if (dashboardState?.summary !== undefined && dashboardState.summary !== null) {
    return (
      <div className="h-full overflow-auto p-6">
        <DeviceOverview capabilities={capabilities} summary={dashboardState.summary} />
      </div>
    );
  }

  if (dashboardState?.adbState.status === "unauthorized") {
    return (
      <EmptyState
        description="Authorize this computer from the Android device, then refresh the ADB connection."
        icon={<AlertTriangle className="h-6 w-6" aria-hidden="true" />}
        title="Device authorization required"
      />
    );
  }

  if (dashboardState?.adbState.status === "offline") {
    return (
      <EmptyState
        description="Reconnect the USB cable or use the reconnect action from the toolbar."
        icon={<AlertTriangle className="h-6 w-6" aria-hidden="true" />}
        title="Device is offline"
      />
    );
  }

  return (
    <EmptyState
      description="Connect an Android device over ADB to view connection status, storage, memory, battery, root status, and bootloader details."
      icon={<Smartphone className="h-6 w-6" aria-hidden="true" />}
      title="No Android device connected"
    />
  );
}
