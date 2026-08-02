import { useEffect, type ReactElement } from "react";
import { AlertTriangle, Info } from "lucide-react";
import { EmptyState } from "@/components/common/empty-state";
import { ErrorView } from "@/components/common/error-view";
import { LoadingView } from "@/components/common/loading-view";
import { DeviceInfoView } from "@/components/device/device-info-view";
import { useAdbStore } from "@/stores/adb-store";
import { useDeviceInfoStore } from "@/stores/device-info-store";
import type { DeviceCapabilities } from "@/types/device-capabilities";
import type { DeviceInfoState } from "@/types/device-info";

export function DeviceInfoPage(): ReactElement {
  const status = useDeviceInfoStore((state) => state.status);
  const deviceInfoState: DeviceInfoState | null = useDeviceInfoStore((state) => state.state);
  const error = useDeviceInfoStore((state) => state.error);
  const load: () => Promise<void> = useDeviceInfoStore((state) => state.load);
  const refreshUsage: () => Promise<void> = useDeviceInfoStore((state) => state.refreshUsage);
  const usage = useDeviceInfoStore((state) => state.usage);
  const capabilities: DeviceCapabilities | null = useAdbStore((state) => state.capabilities);
  const adbStatus = useAdbStore((state) => state.state?.status ?? null);

  useEffect(() => {
    if (status !== "ready") {
      void load();
    }
  }, [load, status]);

  useEffect(() => {
    if (status !== "ready") {
      return;
    }

    void refreshUsage();
    const interval: ReturnType<typeof setInterval> = setInterval(() => {
      void refreshUsage();
    }, 5000);

    return () => clearInterval(interval);
  }, [refreshUsage, status]);

  if (status === "loading" || status === "idle") {
    return <LoadingView label="Loading device information..." />;
  }

  if (adbStatus === "unauthorized") {
    return (
      <EmptyState
        description="Authorize this computer from the Android device, then refresh the ADB connection."
        icon={<AlertTriangle className="h-6 w-6" aria-hidden="true" />}
        title="Device authorization required"
      />
    );
  }

  if (adbStatus === "offline") {
    return (
      <EmptyState
        description="Reconnect the USB cable or use the reconnect action from the toolbar."
        icon={<AlertTriangle className="h-6 w-6" aria-hidden="true" />}
        title="Device is offline"
      />
    );
  }

  if (adbStatus !== "connected" && adbStatus !== "multiple_devices") {
    return (
      <EmptyState
        description="Connect an Android device over ADB to view categorized device information."
        icon={<Info className="h-6 w-6" aria-hidden="true" />}
        title="No Android device connected"
      />
    );
  }

  if (error !== null) {
    return <ErrorView message={error.message} title="Device information could not be loaded" />;
  }

  if (deviceInfoState?.info !== undefined && deviceInfoState.info !== null) {
    return (
      <div className="h-full overflow-auto p-6">
        <DeviceInfoView capabilities={capabilities} info={deviceInfoState.info} usage={usage} />
      </div>
    );
  }

  return (
    <EmptyState
      description="Connect an Android device over ADB to view categorized device information."
      icon={<Info className="h-6 w-6" aria-hidden="true" />}
      title="No Android device connected"
    />
  );
}
