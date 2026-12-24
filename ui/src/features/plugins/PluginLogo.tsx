import { BrandLogo } from "@/components/brand-logo";
import { ICON } from "@/lib/icons";
import { pluginLogo } from "@/lib/logos";

/** The logo of a plugin, or the first letter of its name. */
export function PluginLogo({ name, source }: { name: string; source: string | null }) {
  const logo = pluginLogo(source);
  return (
    <span className="flex size-8 shrink-0 items-center justify-center rounded-lg bg-accent font-semibold text-foreground-dim">
      {logo ? <BrandLogo name={logo} size={ICON.lg} /> : name.charAt(0).toUpperCase()}
    </span>
  );
}
