import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

/** A bordered list of rows split by hairlines (settings, plugins, inbox). */
function ItemGroup({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      data-slot="item-group"
      role="list"
      className={cn(
        "flex flex-col divide-y divide-border rounded-lg border border-border bg-panel",
        className,
      )}
      {...props}
    />
  );
}

function Item({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      data-slot="item"
      role="listitem"
      className={cn("flex items-center gap-3 px-4 py-3.5", className)}
      {...props}
    />
  );
}

function ItemContent({ className, ...props }: ComponentProps<"div">) {
  return (
    <div data-slot="item-content" className={cn("flex min-w-0 flex-1 flex-col", className)} {...props} />
  );
}

function ItemTitle({ className, ...props }: ComponentProps<"div">) {
  return <div data-slot="item-title" className={cn("font-medium", className)} {...props} />;
}

function ItemDescription({ className, ...props }: ComponentProps<"div">) {
  return (
    <div data-slot="item-description" className={cn("text-sm text-muted-foreground", className)} {...props} />
  );
}

function ItemActions({ className, ...props }: ComponentProps<"div">) {
  return (
    <div data-slot="item-actions" className={cn("flex shrink-0 items-center gap-2", className)} {...props} />
  );
}

/** The heading row of a group of rows inside an [`ItemGroup`]: its name and how many. */
function ItemGroupLabel({ className, ...props }: ComponentProps<"div">) {
  return (
    <Item
      data-slot="item-group-label"
      className={cn(
        "gap-2 px-4 py-1.5 text-2xs font-semibold tracking-wide text-muted-foreground uppercase",
        className,
      )}
      {...props}
    />
  );
}

export { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemGroupLabel, ItemTitle };
