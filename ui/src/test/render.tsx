import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, render, renderHook } from "@testing-library/react";
import type { ReactElement, ReactNode } from "react";
import { applyEvent } from "@/app/events";
import type { BackendEvent, BackendEventName, BackendEventPayload } from "@/ipc/api";

/** The query cache of what was rendered last. */
let queryClient: QueryClient;

function withQuery() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  queryClient = client;
  return ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={client}>{children}</QueryClientProvider>
  );
}

export const renderWithQuery = (ui: ReactElement) => render(ui, { wrapper: withQuery() });

export const renderHookWithQuery = <T,>(useHook: () => T) => renderHook(useHook, { wrapper: withQuery() });

/** Sends what is rendered an event, as the backend does. */
export const emit = <Name extends BackendEventName>(name: Name, payload: BackendEventPayload<Name>) =>
  act(() => applyEvent(queryClient, { name, payload } as BackendEvent));
