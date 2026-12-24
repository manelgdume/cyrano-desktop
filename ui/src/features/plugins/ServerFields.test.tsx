import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { EMPTY_DRAFT, type PluginDraft } from "./pluginSpec";
import { ServerFields } from "./ServerFields";

/** The fields for that command or address, and how to read the settings so far. */
function showFields(content: string) {
  let written: PluginDraft = EMPTY_DRAFT;
  function Form() {
    const [draft, setDraft] = useState({ ...EMPTY_DRAFT, content });
    written = draft;
    return <ServerFields draft={draft} onChange={(change) => setDraft({ ...draft, ...change })} />;
  }
  render(<Form />);
  return () => written.settings.map(({ name, value, secret }) => ({ name, value, secret }));
}

test("a key is a secret, and hidden, until it is said that it is not", async () => {
  const read = showFields("npx server");
  await userEvent.click(screen.getByRole("button", { name: "Add a key or variable" }));
  await userEvent.type(screen.getByLabelText("Name of the key or variable"), "REGION");
  const value = screen.getByLabelText("Value of REGION");
  expect(value).toHaveAttribute("type", "password");

  await userEvent.type(value, "eu");
  await userEvent.click(screen.getByRole("checkbox", { name: "Secret" }));

  expect(value).toHaveAttribute("type", "text");
  expect(read()).toEqual([{ name: "REGION", value: "eu", secret: false }]);
});

test("a server on the web has headers", async () => {
  showFields("https://acme.com/mcp");

  await userEvent.click(screen.getByRole("button", { name: "Add a key or header" }));

  expect(screen.getByRole("group", { name: "Keys and headers" })).toBeInTheDocument();
  expect(screen.getByLabelText("Value of Authorization")).toHaveAttribute("placeholder", "Bearer …");
});

test("the row that is removed goes with what it had", async () => {
  const read = showFields("npx server");
  for (const name of ["ONE", "TWO"]) {
    await userEvent.click(screen.getByRole("button", { name: "Add a key or variable" }));
    await userEvent.type(screen.getAllByLabelText("Name of the key or variable").at(-1)!, name);
  }

  await userEvent.click(screen.getByRole("button", { name: "Remove ONE" }));

  expect(read()).toEqual([{ name: "TWO", value: "", secret: true }]);
});

test("a key can't be left without its value, nor have a name with spaces", async () => {
  showFields("npx server");
  await userEvent.click(screen.getByRole("button", { name: "Add a key or variable" }));
  const name = screen.getByLabelText("Name of the key or variable");
  expect(name).toBeValid();

  await userEvent.type(name, "API KEY");

  expect(name).toBeInvalid();
  expect(screen.getByLabelText("Value of API KEY")).toBeInvalid();
});
