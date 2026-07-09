import type { HTMLAttributes, ReactElement } from "react";
import { cn } from "@/utils/cn";

type BadgeTone = "neutral" | "success" | "warning";

type BadgeProps = HTMLAttributes<HTMLSpanElement> & {
  tone: BadgeTone;
};

const toneClassNames: Record<BadgeTone, string> = {
  neutral: "bg-muted text-muted-foreground",
  success: "bg-secondary text-secondary-foreground",
  warning: "bg-accent text-accent-foreground",
};

export function Badge(props: BadgeProps): ReactElement {
  const { className, tone, ...rest } = props;

  return (
    <span
      className={cn("inline-flex items-center rounded px-2 py-1 text-xs font-medium", toneClassNames[tone], className)}
      {...rest}
    />
  );
}
