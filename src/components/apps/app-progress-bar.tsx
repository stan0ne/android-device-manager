import type { ReactElement } from "react";
import { Loader2 } from "lucide-react";
import type { AppProgress } from "@/types/apps";

type AppProgressBarProps = {
  progress: AppProgress | null;
};

export function AppProgressBar(props: AppProgressBarProps): ReactElement | null {
  if (props.progress === null || props.progress.done) {
    return null;
  }

  const percent: number =
    props.progress.total > 0
      ? Math.min(100, Math.round((props.progress.current / props.progress.total) * 100))
      : 0;

  return (
    <div className="mb-3 rounded-lg border border-border bg-card p-3 shadow-sm" role="status">
      <div className="flex items-center gap-2">
        <Loader2 className="h-4 w-4 animate-spin text-primary" aria-hidden="true" />
        <div className="flex flex-1 items-center justify-between text-sm">
          <span className="font-medium">{props.progress.phase}</span>
          <span className="text-xs text-muted-foreground">
            {props.progress.current}/{props.progress.total}
          </span>
        </div>
      </div>
      <div className="mt-2 h-2 w-full overflow-hidden rounded-full bg-muted">
        <div
          className="h-full rounded-full bg-primary transition-all duration-300"
          style={{ width: `${percent}%` }}
        />
      </div>
    </div>
  );
}
