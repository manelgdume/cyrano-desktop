import { useQuery } from "@tanstack/react-query";
import { keys } from "@/app/queries/keys";
import { commands } from "@/ipc/api";

/** The plugins the app suggests, and the skills to bring from their repositories. They come with it, so they don't change while it is open. */
export const useCatalog = () =>
  useQuery({
    queryKey: keys.catalog,
    queryFn: () => commands.listCatalogCommand(),
    staleTime: Infinity,
  });
