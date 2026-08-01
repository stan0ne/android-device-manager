import type { AdbState } from "@/types/adb";
import type { BootloaderStatus, RootStatus } from "@/types/dashboard";

export type GeneralInfo = {
  manufacturer: string;
  brand: string;
  marketName: string;
  model: string;
  device: string;
  codename: string;
  board: string;
  hardware: string;
  imeis: string[];
};

export type AndroidInfo = {
  androidVersion: string;
  apiLevel: string;
  buildNumber: string;
  buildFingerprint: string;
  securityPatch: string;
  kernelVersion: string;
};

export type CpuInfo = {
  architecture: string;
  supportedAbis: string[];
};

export type RamInfo = {
  totalBytes: number;
  availableBytes: number;
};

export type StorageInfo = {
  totalBytes: number;
  availableBytes: number;
};

export type BatteryInfo = {
  status: string | null;
  levelPercent: number | null;
  temperatureCelsius: number | null;
  voltageMillivolts: number | null;
  health: string | null;
};

export type SecurityInfo = {
  selinuxStatus: string;
  rootStatus: RootStatus;
  bootloaderStatus: BootloaderStatus;
};

export type DeviceInfo = {
  general: GeneralInfo;
  android: AndroidInfo;
  cpu: CpuInfo;
  ram: RamInfo | null;
  storage: StorageInfo | null;
  battery: BatteryInfo;
  security: SecurityInfo;
};

export type DeviceInfoState = {
  adbState: AdbState;
  info: DeviceInfo | null;
};

export type DeviceUsage = {
  cpuUsagePercent: number | null;
  ram: RamInfo | null;
};
