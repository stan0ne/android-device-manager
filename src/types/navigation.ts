export type PageId = "dashboard" | "device" | "apps" | "files";

export type NavigationItem = {
  id: PageId;
  label: string;
};
