import type { ReactElement } from "react";
import { FolderOpen } from "lucide-react";
import { EmptyState } from "@/components/common/empty-state";

export function FileManagerPage(): ReactElement {
  return (
    <EmptyState
      description="File browsing and transfer actions will be added after device and root detection are available."
      icon={<FolderOpen className="h-6 w-6" aria-hidden="true" />}
      title="File Manager shell is ready"
    />
  );
}
