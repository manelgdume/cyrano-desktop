import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { vi } from "vitest";
import type { CatalogEntry } from "@/ipc/api";
import { catalogEntry } from "@/test/fakeBackend";
import { CatalogCard } from "./CatalogCard";

type Input = CatalogEntry["inputs"][number];

function showCard(inputs: Input[]) {
  const onInstall = vi.fn();
  render(
    <CatalogCard
      entry={catalogEntry({ id: "acme/w", name: "weather", inputs })}
      busy={false}
      onInstall={onInstall}
    />,
  );
  return onInstall;
}

const units: Input = {
  name: "UNITS",
  description: "",
  required: false,
  secret: false,
  default: "metric",
  prefix: null,
};
const key: Input = { ...units, name: "KEY", required: true, secret: true, default: null };

test("a plugin that needs nothing is installed at once", async () => {
  const onInstall = showCard([]);

  await userEvent.click(screen.getByRole("button", { name: "Install" }));

  expect(onInstall.mock.calls).toEqual([[{}]]);
});

test("a plugin can't be installed until it has what it needs", async () => {
  const onInstall = showCard([units, key]);
  await userEvent.click(screen.getByRole("button", { name: "Set up" }));
  await userEvent.type(screen.getByLabelText("KEY"), " ");
  expect(screen.getByRole("button", { name: "Install" })).toBeDisabled();

  await userEvent.type(screen.getByLabelText("KEY"), "k123{Enter}");

  expect(onInstall.mock.calls).toEqual([[{ KEY: " k123" }]]);
});

test("what is needed can be left as it comes", async () => {
  const onInstall = showCard([{ ...units, required: true }]);
  await userEvent.click(screen.getByRole("button", { name: "Set up" }));

  await userEvent.click(screen.getByRole("button", { name: "Install" }));

  expect(screen.getByLabelText("UNITS")).toBeValid();
  expect(onInstall.mock.calls).toEqual([[{}]]);
});

test("a key is not shown as it is typed", async () => {
  showCard([units, key]);

  await userEvent.click(screen.getByRole("button", { name: "Set up" }));

  expect(screen.getByLabelText("KEY")).toHaveAttribute("type", "password");
  expect(screen.getByLabelText(/UNITS/)).toHaveAttribute("type", "text");
});
