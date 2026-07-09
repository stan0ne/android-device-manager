import type { ReactElement } from "react";
import { ChevronRight } from "lucide-react";
import { cn } from "@/utils/cn";

type FileBreadcrumbProps = {
  path: string;
  onNavigate: (path: string) => void;
};

export function FileBreadcrumb(props: FileBreadcrumbProps): ReactElement {
  const segments: string[] = props.path.split("/").filter((segment) => segment.length > 0);
  const crumbs: { label: string; path: string }[] = [];

  if (props.path.startsWith("/")) {
    crumbs.push({ label: "/", path: "/" });
  }

  let accumulator: string = "";
  for (const segment of segments) {
    accumulator += `/${segment}`;
    crumbs.push({ label: segment, path: accumulator });
  }

  return (
    <nav aria-label="Breadcrumb" className="flex min-w-0 flex-wrap items-center gap-1 text-sm">
      {crumbs.map((crumb, index) => (
        <span className="flex min-w-0 items-center gap-1" key={crumb.path}>
          {index > 0 && <ChevronRight className="h-3.5 w-3.5 shrink-0 text-muted-foreground" aria-hidden="true" />}
          <button
            className={cn(
              "truncate rounded px-1.5 py-0.5",
              index === crumbs.length - 1
                ? "bg-muted font-medium text-foreground"
                : "text-muted-foreground hover:bg-muted",
            )}
            onClick={() => props.onNavigate(crumb.path)}
            type="button"
          >
            {crumb.label}
          </button>
        </span>
      ))}
    </nav>
  );
}
