import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/lib/utils";

/** The rounded card that fills the main area of the window. It clips rather than hides what does not
 *  fit: a hidden overflow still scrolls when something in it takes the focus, such as a menu. */
export function PageCard({
  as: Tag = "main",
  className,
  ...props
}: ComponentProps<"main"> & { as?: "main" | "section" }) {
  return (
    <Tag
      className={cn(
        "flex h-full min-w-0 flex-1 flex-col overflow-clip rounded-lg border border-border bg-card",
        className,
      )}
      {...props}
    />
  );
}

/** A page of the main area: its title bar, and its content scrolling under it. */
export function Page({
  title,
  aside,
  children,
}: {
  title: string;
  /** What goes at the end of the title bar. */
  aside?: ReactNode;
  children: ReactNode;
}) {
  return (
    <PageCard>
      <header className="flex h-12 shrink-0 items-center gap-3 border-b border-border px-4">
        <h1 className="m-0 flex-1 text-sm font-medium">{title}</h1>
        {aside}
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto px-8 pt-8 pb-12">{children}</div>
    </PageCard>
  );
}
