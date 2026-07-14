import type { AdbState } from "@/types/adb";

export type RootStatus = "available" | "unavailable";

export type BootloaderStatus = "locked" | "unlocked" | "unknown";

export type StorageSummary = {
  totalBytes: number;
  availableBytes: number;
};

export type RamSummary = {
  totalBytes: number;
  availableBytes: number;
};

export type BatterySummary = {
  levelPercent: number | null;
  status: string | null;
  temperatureCelsius: number | null;
  voltageMillivolts: number | null;
};

export type DashboardSummary = {
  deviceName: string;
  manufacturer: string;
  model: string;
  androidVersion: string;
  apiLevel: string;
  serialNumber: string;
  rootStatus: RootStatus;
  bootloaderStatus: BootloaderStatus;
  storage: StorageSummary | null;
  ram: RamSummary | null;
  battery: BatterySummary;
  deviceType: "phone" | "tablet";
};

export type DashboardState = {
  adbState: AdbState;
  summary: DashboardSummary | null;
};
