import type { ReactElement } from "react";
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
    <div className="mb-3 rounded-md border border-border bg-card p-2.5" role="status">
      <div className="flex items-center justify-between text-xs text-muted-foreground">
        <span>{props.progress.phase}</span>
        <span>
          {props.progress.current}/{props.progress.total}
        </span>
      </div>
      <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded-full bg-muted">
        <div
          className="h-full rounded-full bg-primary transition-all"
          style={{ width: `${percent}%` }}
        />
      </div>
    </div>
  );
}
