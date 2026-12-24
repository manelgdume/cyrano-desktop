import type { LogoName } from "@/lib/logos";
import { cn } from "@/lib/utils";

const urls = (files: Record<string, string>) =>
  new Map(Object.entries(files).map(([path, url]) => [path.replace(/^.*\/|\.svg$/g, ""), url]));

/** Drawn as they are. */
const COLOR = urls(
  import.meta.glob<string>("@/assets/logos/color/*.svg", { eager: true, query: "?url", import: "default" }),
);
/** They take the color of the text. */
const MONO = urls(
  import.meta.glob<string>("@/assets/logos/mono/*.svg", { eager: true, query: "?url", import: "default" }),
);

/** The logo of a brand. It goes beside its name, so a screen reader skips it. */
export function BrandLogo({
  name,
  size,
  className,
}: {
  name: LogoName;
  /** In px, one of `ICON`. */
  size: number;
  className?: string;
}) {
  const box = { width: size, height: size };
  const color = COLOR.get(name);
  if (color)
    return (
      <img
        src={color}
        alt=""
        data-logo={name}
        draggable={false}
        style={box}
        className={cn("shrink-0", className)}
      />
    );
  const mask = `url("${MONO.get(name)}") center / contain no-repeat`;
  return (
    <span
      aria-hidden
      data-logo={name}
      style={{ ...box, mask, WebkitMask: mask }}
      className={cn("inline-block shrink-0 bg-current", className)}
    />
  );
}

/** Whether there is a file for it. */
export const hasLogo = (name: LogoName) => COLOR.has(name) || MONO.has(name);
