import type { ReactElement } from "react";
import { InfoSection, type InfoItem } from "@/components/device/info-section";
import type { BootloaderStatus, RootStatus } from "@/types/dashboard";
import type { DeviceInfo } from "@/types/device-info";
import { formatBytes } from "@/utils/formatting";

type DeviceInfoViewProps = {
  info: DeviceInfo;
};

function nullableValue(value: string | number | null): string {
  if (value === null) {
    return "Unavailable";
  }

  return String(value);
}

function labelRootStatus(value: RootStatus): string {
  return value === "available" ? "Available" : "Unavailable";
}

function labelBootloaderStatus(value: BootloaderStatus): string {
  if (value === "locked") {
    return "Locked";
  }

  if (value === "unlocked") {
    return "Unlocked";
  }

  return "Unknown";
}

function generalItems(info: DeviceInfo): InfoItem[] {
  return [
    { label: "Manufacturer", value: info.general.manufacturer },
    { label: "Brand", value: info.general.brand },
    { label: "Model", value: info.general.model },
    { label: "Device", value: info.general.device },
    { label: "Codename", value: info.general.codename },
    { label: "Board", value: info.general.board },
    { label: "Hardware", value: info.general.hardware },
  ];
}

function androidItems(info: DeviceInfo): InfoItem[] {
  return [
    { label: "Android Version", value: info.android.androidVersion },
    { label: "API Level", value: info.android.apiLevel },
    { label: "Build Number", value: info.android.buildNumber },
    { label: "Build Fingerprint", value: info.android.buildFingerprint },
    { label: "Security Patch", value: info.android.securityPatch },
    { label: "Kernel Version", value: info.android.kernelVersion },
  ];
}

function cpuItems(info: DeviceInfo): InfoItem[] {
  return [
    { label: "Architecture", value: info.cpu.architecture },
    { label: "Supported ABIs", value: info.cpu.supportedAbis.join(", ") },
  ];
}

function ramItems(info: DeviceInfo): InfoItem[] {
  if (info.ram === null) {
    return [
      { label: "Total", value: "Unavailable" },
      { label: "Available", value: "Unavailable" },
    ];
  }

  return [
    { label: "Total", value: formatBytes(info.ram.totalBytes) },
    { label: "Available", value: formatBytes(info.ram.availableBytes) },
  ];
}

function storageItems(info: DeviceInfo): InfoItem[] {
  if (info.storage === null) {
    return [
      { label: "Total", value: "Unavailable" },
      { label: "Available", value: "Unavailable" },
    ];
  }

  return [
    { label: "Total", value: formatBytes(info.storage.totalBytes) },
    { label: "Available", value: formatBytes(info.storage.availableBytes) },
  ];
}

function batteryItems(info: DeviceInfo): InfoItem[] {
  const temperature: string =
    info.battery.temperatureCelsius === null ? "Unavailable" : `${info.battery.temperatureCelsius.toFixed(1)} C`;
  const voltage: string =
    info.battery.voltageMillivolts === null ? "Unavailable" : `${info.battery.voltageMillivolts} mV`;

  return [
    { label: "Status", value: nullableValue(info.battery.status) },
    { label: "Level", value: info.battery.levelPercent === null ? "Unavailable" : `${info.battery.levelPercent}%` },
    { label: "Temperature", value: temperature },
    { label: "Voltage", value: voltage },
    { label: "Health", value: nullableValue(info.battery.health) },
  ];
}

function securityItems(info: DeviceInfo): InfoItem[] {
  return [
    { label: "SELinux Status", value: info.security.selinuxStatus },
    { label: "Root Status", value: labelRootStatus(info.security.rootStatus) },
    { label: "Bootloader", value: labelBootloaderStatus(info.security.bootloaderStatus) },
  ];
}

export function DeviceInfoView(props: DeviceInfoViewProps): ReactElement {
  const info: DeviceInfo = props.info;

  return (
    <div className="space-y-5">
      <div>
        <h1 className="text-2xl font-semibold">Device Information</h1>
        <p className="mt-1 text-sm text-muted-foreground">
          {info.general.manufacturer} {info.general.model}
        </p>
      </div>
      <section className="grid gap-4 lg:grid-cols-2">
        <InfoSection items={generalItems(info)} title="General" />
        <InfoSection items={androidItems(info)} title="Android" />
        <InfoSection items={cpuItems(info)} title="CPU" />
        <InfoSection items={ramItems(info)} title="RAM" />
        <InfoSection items={storageItems(info)} title="Storage" />
        <InfoSection items={batteryItems(info)} title="Battery" />
        <InfoSection items={securityItems(info)} title="Security" />
      </section>
    </div>
  );
}
