import { onlineManager } from "@tanstack/react-query";
import { afterEach, beforeEach } from "vitest";
import { queryClient } from "./client";

beforeEach(() => onlineManager.setOnline(false));
afterEach(() => onlineManager.setOnline(true));

test("the backend is asked without a network", async () => {
  expect(await queryClient.fetchQuery({ queryKey: ["offline"], queryFn: () => "read" })).toBe("read");
});

test("the backend is told things without a network", async () => {
  const mutation = queryClient.getMutationCache().build(queryClient, { mutationFn: async () => "saved" });

  expect(await mutation.execute(undefined)).toBe("saved");
});
