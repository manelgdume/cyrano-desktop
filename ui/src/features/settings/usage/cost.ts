import { language, t } from "@/app/i18n";
import type { UsageTotal } from "@/ipc/api";

/** `$12.50`, `$0.0042`: more decimals for the small amounts a single session costs. */
export function formatDollars(dollars: number): string {
  const format = (amount: number, digits: number) =>
    new Intl.NumberFormat(language(), {
      style: "currency",
      currency: "USD",
      currencyDisplay: "narrowSymbol",
      minimumFractionDigits: 2,
      maximumFractionDigits: digits,
    }).format(amount);
  if (dollars > 0 && dollars < 0.0001) return `< ${format(0.0001, 4)}`;
  return format(dollars, dollars < 1 ? 4 : 2);
}

const pricedCalls = ({ calls, freeCalls, unpricedCalls, unmeasuredCalls }: UsageTotal) =>
  calls - freeCalls - unpricedCalls - unmeasuredCalls;

/** What it cost or, when no part of that is known, why. */
export function costLabel(total: UsageTotal): string {
  if (pricedCalls(total) > 0) return formatDollars(total.dollars);
  if (total.unpricedCalls > 0) return t("No price");
  if (total.unmeasuredCalls > 0) return t("Not measured");
  return t("Free");
}

/** The calls a cost leaves out, if any. */
export function missingLabel(total: UsageTotal): string | null {
  if (pricedCalls(total) === 0) return null;
  const missing = [
    total.unpricedCalls > 0 && t("{count} without a price", { count: total.unpricedCalls }),
    total.unmeasuredCalls > 0 && t("{count} not measured", { count: total.unmeasuredCalls }),
  ].filter(Boolean);
  return missing.length > 0 ? missing.join(" · ") : null;
}
