import { QueryClient } from "@tanstack/react-query";

/** Everything asks the backend, on this computer. By default React Query would hold it all back
 *  while there is no network. */
const networkMode = "always";

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: { networkMode, staleTime: 30_000, retry: false, refetchOnWindowFocus: false },
    mutations: { networkMode },
  },
});
