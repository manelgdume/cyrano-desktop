import { Sparkles } from "lucide-react";
import { BrandLogo } from "@/components/brand-logo";
import type { Model } from "@/ipc/api";
import { ICON } from "@/lib/icons";
import { modelLogo } from "@/lib/logos";

/** The logo of the family of a model, or an icon for one that is not known. */
export function ModelLogo({ model }: { model?: Model }) {
  const logo = model && modelLogo(model);
  return logo ? <BrandLogo name={logo} size={ICON.sm} /> : <Sparkles size={ICON.sm} className="shrink-0" />;
}
