import type { ReactElement } from "react";
import { PackageSearch } from "lucide-react";
import { EmptyState } from "@/components/common/empty-state";

export function AppManagerPage(): ReactElement {
  return (
    <EmptyState
      description="Application listing, filtering, sorting, and package actions are intentionally reserved for the Application Manager milestone."
      icon={<PackageSearch className="h-6 w-6" aria-hidden="true" />}
      title="Application Manager shell is ready"
    />
  );
}
