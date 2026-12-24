import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useRowMenu } from "./useRowMenu";

function Row() {
  const { open, openFor } = useRowMenu();
  return (
    <button onClick={openFor("session", "s1")} onContextMenu={openFor("session", "s1")}>
      {JSON.stringify(open)}
    </button>
  );
}

const shown = () => JSON.parse(screen.getByRole("button").textContent!);

test("a right-click opens the menu under the pointer", () => {
  render(<Row />);

  fireEvent.contextMenu(screen.getByRole("button"), { clientX: 40, clientY: 50 });

  expect(shown()).toEqual({ kind: "session", id: "s1", x: 40, y: 50 });
});

test("near the edges the menu stays inside the window", () => {
  render(<Row />);

  fireEvent.contextMenu(screen.getByRole("button"), {
    clientX: window.innerWidth,
    clientY: window.innerHeight,
  });

  expect(shown()).toMatchObject({ x: window.innerWidth - 216, y: window.innerHeight - 140 });
});

test("a button opens the menu under itself", async () => {
  render(<Row />);
  screen.getByRole("button").getBoundingClientRect = () => ({ left: 20, bottom: 30 }) as DOMRect;

  await userEvent.click(screen.getByRole("button"));

  expect(shown()).toMatchObject({ x: 20, y: 34 });
});
