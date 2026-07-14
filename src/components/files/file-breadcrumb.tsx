import type { ReactElement } from "react";
import { ChevronRight, Home } from "lucide-react";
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
              "truncate rounded-lg px-2 py-1 transition-colors",
              index === crumbs.length - 1
                ? "bg-primary/10 font-medium text-primary"
                : "text-muted-foreground hover:bg-muted hover:text-foreground",
            )}
            onClick={() => props.onNavigate(crumb.path)}
            type="button"
          >
            {index === 0 && crumb.label === "/" ? (
              <span className="flex items-center gap-1">
                <Home className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Root</span>
              </span>
            ) : (
              crumb.label
            )}
          </button>
        </span>
      ))}
    </nav>
  );
}
