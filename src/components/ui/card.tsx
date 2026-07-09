import type { HTMLAttributes, ReactElement } from "react";
import { cn } from "@/utils/cn";

export function Card(props: HTMLAttributes<HTMLDivElement>): ReactElement {
  const { className, ...rest } = props;

  return (
    <div
      className={cn("rounded-md border border-border bg-card text-card-foreground", className)}
      {...rest}
    />
  );
}
