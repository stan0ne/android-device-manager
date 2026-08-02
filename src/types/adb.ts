export type AdbExecutableSource = "custom" | "environment" | "path" | "common_location";

export type AdbDeviceState =
  | "connected"
  | "unauthorized"
  | "offline"
  | "recovery"
  | "sideload"
  | "bootloader"
  | "unknown";

export type AdbConnectionStatus =
  | "adb_not_found"
  | "no_device"
  | "connected"
  | "unauthorized"
  | "offline"
  | "multiple_devices";

export type AdbExecutable = {
  path: string;
  source: AdbExecutableSource;
};

export type AdbVersion = {
  versionLine: string;
  details: string[];
};

export type AdbDevice = {
  serialNumber: string;
  state: AdbDeviceState;
  description: string | null;
};

export type AdbState = {
  executable: AdbExecutable | null;
  version: AdbVersion | null;
  devices: AdbDevice[];
  selectedDevice: AdbDevice | null;
  status: AdbConnectionStatus;
  message: string;
};

export type AdbSettings = {
  customAdbPath: string | null;
  selectedDeviceSerial: string | null;
};
