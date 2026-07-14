export type FileEntry = {
  name: string;
  path: string;
  isDir: boolean;
  isSymlink: boolean;
  size: number;
  permissions: string;
};

export type FileManagerState = {
  rootAvailable: boolean;
  roots: string[];
};

export type FileContent = {
  name: string;
  dataBase64: string;
  mimeType: string;
};

export type FileProgress = {
  phase: string;
  current: number;
  total: number;
  done: boolean;
};

export type FileNotify = {
  id: number;
  level: "success" | "error" | "info";
  message: string;
};
