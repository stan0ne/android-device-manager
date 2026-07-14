import type { ReactElement, ReactNode } from "react";
import { Card } from "@/components/ui/card";

type SummaryCardProps = {
  title: string;
  value: string;
  detail: string;
  icon: ReactNode;
};

export function SummaryCard(props: SummaryCardProps): ReactElement {
  return (
    <Card className="flex min-h-28 items-center gap-4 p-4">
      <div className="flex h-11 w-11 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary dark:bg-primary/20">
        {props.icon}
      </div>
      <div className="min-w-0">
        <p className="text-sm text-muted-foreground">{props.title}</p>
        <p className="mt-1 truncate text-xl font-semibold">{props.value}</p>
        <p className="mt-2 text-sm text-muted-foreground">{props.detail}</p>
      </div>
    </Card>
  );
}
