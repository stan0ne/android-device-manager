export type AppType = "system" | "user";

export type AppSortField = "name" | "package" | "install_time";

export type AppFilter = {
  appType: AppType | null;
  enabled: boolean | null;
  query: string;
};

export type AppSort = {
  field: AppSortField;
  ascending: boolean;
};

export type InstalledApp = {
  packageName: string;
  appName: string;
  versionName: string;
  versionCode: string;
  apkPath: string;
  apkSizeBytes: number;
  appType: AppType;
  enabled: boolean;
  installedAt: number | null;
  icon: string | null;
};

export type AppProgress = {
  phase: string;
  current: number;
  total: number;
  done: boolean;
};

export type AppNotify = {
  level: "success" | "error" | "info";
  message: string;
};

export type AppAction =
  | "enable"
  | "disable"
  | "force_stop"
  | "clear_cache"
  | "clear_data"
  | "uninstall";

export type AppLabelUpdate = {
  packageName: string;
  label: string;
};

export type QueueStatus = "pending" | "processing" | "completed" | "failed";

export type ActionQueueItem = {
  id: string;
  packageName: string;
  appName: string;
  action: AppAction;
  status: QueueStatus;
  error?: string;
};

export type NotificationItem = {
  id: string;
  packageName: string;
  appName: string;
  message: string;
  level: "success" | "error" | "info";
  timestamp: number;
  read: boolean;
};
