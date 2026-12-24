import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { commands, type UsagePeriod } from "@/ipc/api";
import { keys } from "./keys";

/** Asked for again each time it is opened: the agents spend while it is not on screen. */
export const useUsage = (period: UsagePeriod) =>
  useQuery({
    queryKey: keys.usage(period),
    queryFn: () => commands.getUsageCommand({ period }),
    staleTime: 0,
    placeholderData: keepPreviousData,
  });
