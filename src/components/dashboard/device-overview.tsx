import type { ReactElement } from "react";
import {
  BatteryCharging,
  CheckCircle2,
  Cpu,
  Database,
  HardDrive,
  LockKeyhole,
  ShieldCheck,
  Smartphone,
  Tablet,
} from "lucide-react";
import { SummaryCard } from "@/components/dashboard/summary-card";
import { Card } from "@/components/ui/card";
import type { DeviceCapabilities } from "@/types/device-capabilities";
import type { DashboardSummary } from "@/types/dashboard";
import { formatBytes, formatPercentage } from "@/utils/formatting";

type DeviceOverviewProps = {
  summary: DashboardSummary;
  capabilities: DeviceCapabilities | null;
};

function labelRootStatus(value: DashboardSummary["rootStatus"]): string {
  return value === "available" ? "Available" : "Unavailable";
}

function labelBootloaderStatus(value: DashboardSummary["bootloaderStatus"]): string {
  if (value === "locked") {
    return "Locked";
  }
  if (value === "unlocked") {
    return "Unlocked";
  }
  return "Unknown";
}

function storageDetail(summary: DashboardSummary): string {
  if (summary.storage === null) {
    return "Storage information is unavailable.";
  }
  return `${formatBytes(summary.storage.availableBytes)} available of ${formatBytes(summary.storage.totalBytes)}`;
}

function ramDetail(summary: DashboardSummary): string {
  if (summary.ram === null) {
    return "RAM information is unavailable.";
  }
  return `${formatBytes(summary.ram.availableBytes)} available of ${formatBytes(summary.ram.totalBytes)}`;
}

function storageValue(summary: DashboardSummary): string {
  if (summary.storage === null) {
    return "Unavailable";
  }
  return `${formatPercentage(summary.storage.availableBytes, summary.storage.totalBytes)} free`;
}

function ramValue(summary: DashboardSummary): string {
  if (summary.ram === null) {
    return "Unavailable";
  }
  return `${formatPercentage(summary.ram.availableBytes, summary.ram.totalBytes)} free`;
}

function batteryValue(summary: DashboardSummary): string {
  if (summary.battery.levelPercent === null) {
    return "Unavailable";
  }
  return `${summary.battery.levelPercent}%`;
}

function batteryDetail(summary: DashboardSummary): string {
  const status: string = summary.battery.status ?? "Unknown";
  const temperature: string =
    summary.battery.temperatureCelsius === null
      ? "temperature unavailable"
      : `${summary.battery.temperatureCelsius.toFixed(1)} C`;
  const voltage: string =
    summary.battery.voltageMillivolts === null
      ? "voltage unavailable"
      : `${summary.battery.voltageMillivolts} mV`;
  return `${status}, ${temperature}, ${voltage}`;
}

export function DeviceOverview(props: DeviceOverviewProps): ReactElement {
  const summary: DashboardSummary = props.summary;
  const capabilities: DeviceCapabilities | null = props.capabilities;

  const compatibilityDetail: string = capabilities === null
    ? "Capability detection is unavailable."
    : `App labels: ${capabilities.supportsShowLabel ? "supported" : "fallback"} · Cache-only clear: ${capabilities.supportsCacheOnlyClear ? "supported" : capabilities.rootAvailable ? "root fallback" : "unsupported"} · IMEI: ${capabilities.imeiReadable ? "readable" : "blocked on this version"}`;

  return (
    <div className="space-y-6">
      <Card className="overflow-hidden p-0">
        <div className="bg-gradient-to-r from-primary/5 to-primary/10 p-6">
          <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
            <div className="flex items-center gap-5">
              <div className="flex h-16 w-16 shrink-0 items-center justify-center rounded-2xl bg-primary/15 text-primary">
                {summary.deviceType === "tablet" ? (
                  <Tablet className="h-8 w-8" aria-hidden="true" />
                ) : (
                  <Smartphone className="h-8 w-8" aria-hidden="true" />
                )}
              </div>
              <div className="min-w-0">
                <p className="text-sm font-medium text-muted-foreground">Connected device</p>
                <h1 className="mt-1 truncate text-2xl font-semibold">{summary.deviceName}</h1>
                <p className="mt-1.5 text-sm text-muted-foreground">
                  {summary.manufacturer} {summary.model}
                </p>
              </div>
            </div>
            <div className="grid grid-cols-1 gap-3 text-center text-sm sm:grid-cols-3">
              <div className="rounded-md border border-border bg-card/50 p-3 backdrop-blur-sm">
                <p className="text-xs text-muted-foreground">Android</p>
                <p className="mt-1 font-medium">{summary.androidVersion}</p>
              </div>
              <div className="rounded-md border border-border bg-card/50 p-3 backdrop-blur-sm">
                <p className="text-xs text-muted-foreground">API Level</p>
                <p className="mt-1 font-medium">{summary.apiLevel}</p>
              </div>
              <div className="rounded-md border border-border bg-card/50 p-3 backdrop-blur-sm">
                <p className="text-xs text-muted-foreground">Serial</p>
                <p className="mt-1 max-w-44 truncate font-medium">{summary.serialNumber}</p>
              </div>
            </div>
          </div>
        </div>
      </Card>

      <section className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
        <SummaryCard
          detail={`Bootloader is ${labelBootloaderStatus(summary.bootloaderStatus).toLowerCase()}.`}
          icon={<LockKeyhole className="h-6 w-6" aria-hidden="true" />}
          title="Bootloader"
          value={labelBootloaderStatus(summary.bootloaderStatus)}
        />
        <SummaryCard
          detail="Root-only features are enabled only when root is available."
          icon={<ShieldCheck className="h-6 w-6" aria-hidden="true" />}
          title="Root Status"
          value={labelRootStatus(summary.rootStatus)}
        />
        <SummaryCard
          detail={compatibilityDetail}
          icon={<CheckCircle2 className="h-6 w-6" aria-hidden="true" />}
          title="Compatibility"
          value={capabilities === null ? "Unknown" : `Android ${capabilities.androidRelease} (API ${capabilities.apiLevel})`}
        />
        <SummaryCard
          detail={storageDetail(summary)}
          icon={<HardDrive className="h-6 w-6" aria-hidden="true" />}
          title="Storage"
          value={storageValue(summary)}
        />
        <SummaryCard
          detail={ramDetail(summary)}
          icon={<Cpu className="h-6 w-6" aria-hidden="true" />}
          title="RAM"
          value={ramValue(summary)}
        />
        <SummaryCard
          detail={batteryDetail(summary)}
          icon={<BatteryCharging className="h-6 w-6" aria-hidden="true" />}
          title="Battery"
          value={batteryValue(summary)}
        />
        <SummaryCard
          detail={`${summary.manufacturer} ${summary.model}`}
          icon={<Smartphone className="h-6 w-6" aria-hidden="true" />}
          title="Device"
          value={summary.deviceName}
        />
        <SummaryCard
          detail="Dashboard data is collected with stable ADB shell commands."
          icon={<Database className="h-6 w-6" aria-hidden="true" />}
          title="Data Source"
          value="ADB"
        />
      </section>
    </div>
  );
}
