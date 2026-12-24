import type { Usage, UsageTotal } from "@/ipc/api";

/** Ten calls, all with a price unless the test says otherwise. */
export const usageTotal = (total: Partial<UsageTotal>): UsageTotal => ({
  dollars: 0,
  promptTokens: 0,
  cachedTokens: 0,
  outputTokens: 0,
  calls: 10,
  freeCalls: 0,
  unpricedCalls: 0,
  unmeasuredCalls: 0,
  ...total,
});

export const noUsage: Usage = { total: usageTotal({ calls: 0 }), providers: [], sessions: [] };
