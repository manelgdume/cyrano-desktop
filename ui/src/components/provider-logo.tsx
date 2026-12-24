import type { ReactNode } from "react";
import { BrandLogo } from "@/components/brand-logo";
import { ICON } from "@/lib/icons";
import { providerLogo } from "@/lib/logos";

/** The logo of a provider of models, or `fallback` for a server of the user. */
export function ProviderLogo({
  id,
  size = ICON.sm,
  fallback = null,
}: {
  id: string;
  size?: number;
  fallback?: ReactNode;
}) {
  const logo = providerLogo(id);
  return logo ? <BrandLogo name={logo} size={size} /> : fallback;
}
