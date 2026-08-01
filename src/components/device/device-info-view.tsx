import type { ReactElement } from "react";
import {
  BatteryCharging,
  Cpu,
  HardDrive,
  LockKeyhole,
  MemoryStick,
  Microchip,
  MonitorCog,
  ShieldCheck,
  Smartphone,
  CircuitBoard,
} from "lucide-react";
import { InfoCard } from "@/components/device/info-card";
import { InfoRow } from "@/components/device/info-row";
import { Card } from "@/components/ui/card";
import type { BootloaderStatus, RootStatus } from "@/types/dashboard";
import type { DeviceCapabilities } from "@/types/device-capabilities";
import type { DeviceInfo, DeviceUsage, RamInfo } from "@/types/device-info";
import { formatBytes } from "@/utils/formatting";
import { cn } from "@/utils/cn";

type DeviceInfoViewProps = {
  info: DeviceInfo;
  capabilities: DeviceCapabilities | null;
  usage: DeviceUsage | null;
};

function nullableValue(value: string | number | null): string {
  if (value === null) return "Unavailable";
  return String(value);
}

function labelRootStatus(value: RootStatus): string {
  return value === "available" ? "Available" : "Unavailable";
}

function labelBootloaderStatus(value: BootloaderStatus): string {
  if (value === "locked") return "Locked";
  if (value === "unlocked") return "Unlocked";
  return "Unknown";
}

function ramUsagePercent(info: DeviceInfo, usageRam: RamInfo | null): number | null {
  const ram: RamInfo | null = usageRam ?? info.ram;
  if (ram === null) return null;
  return Math.round((1 - ram.availableBytes / ram.totalBytes) * 100);
}

function storageUsagePercent(info: DeviceInfo): number | null {
  if (info.storage === null) return null;
  return Math.round((1 - info.storage.availableBytes / info.storage.totalBytes) * 100);
}

function batteryLevel(info: DeviceInfo): number {
  return info.battery.levelPercent ?? 0;
}

function isCharging(info: DeviceInfo): boolean {
  const s = info.battery.status?.toLowerCase() ?? "";
  return s.includes("charg") || s.includes("full");
}

export function DeviceInfoView(props: DeviceInfoViewProps): ReactElement {
  const info: DeviceInfo = props.info;
  const capabilities: DeviceCapabilities | null = props.capabilities;
  const usage: DeviceUsage | null = props.usage;

  const liveRam: RamInfo | null = usage?.ram ?? info.ram;
  const ramPercent: number | null = ramUsagePercent(info, usage?.ram ?? null);
  const cpuPercent: number | null = usage?.cpuUsagePercent ?? null;

  return (
    <div className="space-y-6">
      <Card className="overflow-hidden p-0">
        <div className="bg-gradient-to-r from-violet-500/10 to-violet-500/5 p-6">
          <div className="flex items-center gap-5">
            <div className="flex h-16 w-16 shrink-0 items-center justify-center rounded-2xl bg-violet-500/15 text-violet-600 dark:text-violet-400">
              <Smartphone className="h-8 w-8" aria-hidden="true" />
            </div>
            <div className="min-w-0">
              <p className="text-sm font-medium text-muted-foreground">Device Information</p>
              <h1 className="mt-1 truncate text-2xl font-semibold">
                {info.general.marketName || info.general.model}
              </h1>
              <p className="mt-1.5 text-sm text-muted-foreground">
                {info.general.manufacturer} &middot; {info.general.model} &middot; {info.android.androidVersion} (API {info.android.apiLevel})
              </p>
            </div>
          </div>
        </div>
      </Card>

      <section className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
        <InfoCard accent="violet" icon={<Smartphone className="h-5 w-5" aria-hidden="true" />} title="General">
          <InfoRow label="Manufacturer" value={info.general.manufacturer} />
          <InfoRow label="Brand" value={info.general.brand} />
          {info.general.marketName !== "" && <InfoRow label="Market Name" value={info.general.marketName} />}
          <InfoRow label="Model" value={info.general.model} />
          <InfoRow label="Device" value={info.general.device} />
          <InfoRow label="Codename" value={info.general.codename} />
          <InfoRow label="Board" value={info.general.board} />
          <InfoRow label="Hardware" value={info.general.hardware} />
          {info.general.imeis.length > 0 ? (
            info.general.imeis.map((imei, i) => (
              <InfoRow key={i} label={`IMEI ${i + 1}`} value={imei} />
            ))
          ) : capabilities !== null && capabilities.imeiReadable === false ? (
            <InfoRow
              label="IMEI"
              value="Not readable on this Android version"
            />
          ) : (
            <InfoRow label="IMEI" value="Unavailable" />
          )}
        </InfoCard>

        <InfoCard accent="sky" icon={<MonitorCog className="h-5 w-5" aria-hidden="true" />} title="Android">
          <InfoRow label="Version" value={info.android.androidVersion} />
          <InfoRow label="API Level" value={info.android.apiLevel} />
          <InfoRow label="Build Number" value={info.android.buildNumber} />
          <InfoRow label="Build Fingerprint" value={info.android.buildFingerprint} />
          <InfoRow label="Security Patch" value={info.android.securityPatch} />
          <InfoRow label="Kernel" value={info.android.kernelVersion} />
        </InfoCard>

        <InfoCard accent="emerald" icon={<Microchip className="h-5 w-5" aria-hidden="true" />} title="CPU">
          <InfoRow label="Architecture" value={info.cpu.architecture} />
          <InfoRow label="Supported ABIs" value={info.cpu.supportedAbis.join(", ")} />
          {cpuPercent !== null && (
            <div className="mt-2">
              <div className="flex items-center justify-between text-xs text-muted-foreground">
                <span>Usage</span>
                <span>{cpuPercent.toFixed(0)}%</span>
              </div>
              <div className="mt-1 h-2 w-full overflow-hidden rounded-full bg-muted">
                <div
                  className={cn(
                    "h-full rounded-full transition-all",
                    cpuPercent > 80 ? "bg-destructive" : "bg-emerald-500",
                  )}
                  style={{ width: `${cpuPercent}%` }}
                />
              </div>
            </div>
          )}
        </InfoCard>

        <InfoCard accent="amber" icon={<MemoryStick className="h-5 w-5" aria-hidden="true" />} title="RAM">
          {liveRam ? (
            <>
              <InfoRow label="Total" value={formatBytes(liveRam.totalBytes)} />
              <InfoRow label="Available" value={formatBytes(liveRam.availableBytes)} />
              {ramPercent !== null && (
                <div className="mt-2">
                  <div className="flex items-center justify-between text-xs text-muted-foreground">
                    <span>Usage</span>
                    <span>{ramPercent}%</span>
                  </div>
                  <div className="mt-1 h-2 w-full overflow-hidden rounded-full bg-muted">
                    <div
                      className={cn(
                        "h-full rounded-full transition-all",
                        ramPercent > 80 ? "bg-destructive" : "bg-amber-500",
                      )}
                      style={{ width: `${ramPercent}%` }}
                    />
                  </div>
                </div>
              )}
            </>
          ) : (
            <InfoRow label="Available" value="Unavailable" />
          )}
        </InfoCard>

        <InfoCard accent="violet" icon={<HardDrive className="h-5 w-5" aria-hidden="true" />} title="Storage">
          {info.storage ? (
            <>
              <InfoRow label="Total" value={formatBytes(info.storage.totalBytes)} />
              <InfoRow label="Available" value={formatBytes(info.storage.availableBytes)} />
              <div className="mt-2">
                <div className="flex items-center justify-between text-xs text-muted-foreground">
                  <span>Usage</span>
                  <span>{storageUsagePercent(info)}%</span>
                </div>
                <div className="mt-1 h-2 w-full overflow-hidden rounded-full bg-muted">
                  <div
                    className={cn(
                      "h-full rounded-full transition-all",
                      storageUsagePercent(info)! > 85 ? "bg-destructive" : "bg-violet-500",
                    )}
                    style={{ width: `${storageUsagePercent(info)}%` }}
                  />
                </div>
              </div>
            </>
          ) : (
            <InfoRow label="Available" value="Unavailable" />
          )}
        </InfoCard>

        <InfoCard accent="amber" icon={<BatteryCharging className="h-5 w-5" aria-hidden="true" />} title="Battery">
          <InfoRow
            label="Level"
            value={info.battery.levelPercent === null ? "Unavailable" : `${info.battery.levelPercent}%`}
          />
          <InfoRow label="Status" value={nullableValue(info.battery.status)} />
          <InfoRow label="Health" value={nullableValue(info.battery.health)} />
          <InfoRow
            label="Temperature"
            value={info.battery.temperatureCelsius === null ? "Unavailable" : `${info.battery.temperatureCelsius.toFixed(1)}°C`}
          />
          <InfoRow
            label="Voltage"
            value={info.battery.voltageMillivolts === null ? "Unavailable" : `${info.battery.voltageMillivolts} mV`}
          />
          <div className="mt-2">
            <div className="h-2 w-full overflow-hidden rounded-full bg-muted">
              <div
                className={cn(
                  "h-full rounded-full transition-all",
                  isCharging(info) ? "bg-amber-500" : batteryLevel(info) < 20 ? "bg-destructive" : "bg-amber-500",
                )}
                style={{ width: `${batteryLevel(info)}%` }}
              />
            </div>
          </div>
        </InfoCard>

        <InfoCard accent="sky" icon={<ShieldCheck className="h-5 w-5" aria-hidden="true" />} title="Security" className="md:col-span-2 xl:col-span-1">
          <InfoRow label="SELinux" value={info.security.selinuxStatus} />
          <InfoRow label="Root Status" value={labelRootStatus(info.security.rootStatus)} />
          <InfoRow label="Bootloader" value={labelBootloaderStatus(info.security.bootloaderStatus)} />
        </InfoCard>

        {capabilities !== null && (
          <InfoCard
            accent="emerald"
            icon={<CircuitBoard className="h-5 w-5" aria-hidden="true" />}
            title="Supported Features"
            className="md:col-span-2 xl:col-span-1"
          >
            <InfoRow label="Android" value={`${capabilities.androidRelease} (API ${capabilities.apiLevel})`} />
            <InfoRow
              label="App labels"
              value={capabilities.supportsShowLabel ? "Show-label supported" : "Dumpsys/pull fallback"}
            />
            <InfoRow
              label="Cache-only clear"
              value={
                capabilities.supportsCacheOnlyClear
                  ? "Supported"
                  : capabilities.rootAvailable
                    ? "Via root fallback"
                    : "Not supported"
              }
            />
            <InfoRow
              label="IMEI"
              value={
                capabilities.imeiReadable
                  ? "Readable"
                  : "Not readable on this Android version"
              }
            />
            <InfoRow label="Storage roots" value={capabilities.storageRoots.join(", ")} />
          </InfoCard>
        )}
      </section>
    </div>
  );
}
