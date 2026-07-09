import type { ReactElement } from "react";
import { Card } from "@/components/ui/card";

export type InfoItem = {
  label: string;
  value: string;
};

type InfoSectionProps = {
  title: string;
  items: InfoItem[];
};

export function InfoSection(props: InfoSectionProps): ReactElement {
  return (
    <Card className="p-4">
      <h2 className="text-base font-semibold">{props.title}</h2>
      <dl className="mt-4 grid gap-3">
        {props.items.map((item: InfoItem) => (
          <div className="grid gap-1 border-b border-border pb-3 last:border-b-0 last:pb-0" key={item.label}>
            <dt className="text-xs font-medium uppercase text-muted-foreground">{item.label}</dt>
            <dd className="break-words text-sm">{item.value}</dd>
          </div>
        ))}
      </dl>
    </Card>
  );
}
