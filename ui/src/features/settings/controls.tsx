import type { ReactNode } from "react";
import { Item, ItemActions, ItemContent, ItemDescription, ItemTitle } from "@/components/ui/item";

/** What a section is for. Its name is already in the panel header, so the heading is only
 *  for screen readers. */
export function SectionTitle({ title, description }: { title: string; description: string }) {
  return (
    <div>
      <h4 className="sr-only">{title}</h4>
      <p className="m-0 text-sm text-muted-foreground">{description}</p>
    </div>
  );
}

/** One setting: its name and hint, and the control for it. */
export function Row({ title, hint, children }: { title: ReactNode; hint?: ReactNode; children?: ReactNode }) {
  return (
    <Item className="flex-wrap">
      <ItemContent className="min-w-40">
        <ItemTitle>{title}</ItemTitle>
        {hint && <ItemDescription>{hint}</ItemDescription>}
      </ItemContent>
      {children && <ItemActions>{children}</ItemActions>}
    </Item>
  );
}
