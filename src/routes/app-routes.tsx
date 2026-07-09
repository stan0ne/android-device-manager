import type { ReactElement } from "react";
import { AppManagerPage } from "@/pages/app-manager-page";
import { DashboardPage } from "@/pages/dashboard-page";
import { DeviceInfoPage } from "@/pages/device-info-page";
import { FileManagerPage } from "@/pages/file-manager-page";
import type { NavigationItem, PageId } from "@/types/navigation";

export const navigationItems: NavigationItem[] = [
  { id: "dashboard", label: "Dashboard" },
  { id: "device", label: "Device Information" },
  { id: "apps", label: "Application Manager" },
  { id: "files", label: "File Manager" },
];

export function resolvePage(pageId: PageId): ReactElement {
  switch (pageId) {
    case "dashboard":
      return <DashboardPage />;
    case "device":
      return <DeviceInfoPage />;
    case "apps":
      return <AppManagerPage />;
    case "files":
      return <FileManagerPage />;
  }
}
