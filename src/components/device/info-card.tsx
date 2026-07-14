import type { ReactElement, ReactNode } from "react";
import { Card } from "@/components/ui/card";
import { cn } from "@/utils/cn";

const accentClasses: Record<string, string> = {
  violet: "bg-violet-100 text-violet-600 dark:bg-violet-950 dark:text-violet-400",
  emerald: "bg-emerald-100 text-emerald-600 dark:bg-emerald-950 dark:text-emerald-400",
  amber: "bg-amber-100 text-amber-600 dark:bg-amber-950 dark:text-amber-400",
  sky: "bg-sky-100 text-sky-600 dark:bg-sky-950 dark:text-sky-400",
};

type InfoCardProps = {
  title: string;
  icon: ReactNode;
  children: ReactNode;
  className?: string;
  accent?: "violet" | "emerald" | "amber" | "sky";
};

export function InfoCard(props: InfoCardProps): ReactElement {
  return (
    <Card className={cn("p-4", props.className)}>
      <div className="flex items-center gap-3">
        <div
          className={cn(
            "flex h-8 w-8 items-center justify-center rounded-lg",
            props.accent ? accentClasses[props.accent] : "bg-primary/10 text-primary dark:bg-primary/20",
          )}
        >
          {props.icon}
        </div>
        <h2 className="text-sm font-semibold">{props.title}</h2>
      </div>
      <div className="mt-4 space-y-2">{props.children}</div>
    </Card>
  );
}
