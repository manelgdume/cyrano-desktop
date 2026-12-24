import { fireEvent, render, screen } from "@testing-library/react";
import { useStickToBottom } from "./useStickToBottom";

/** A box 100 px high that shows `height` px of content, which jsdom doesn't lay out. */
function Box({ id, height }: { id: string; height: number }) {
  const { box, onScroll } = useStickToBottom(id);
  const measured = (element: HTMLDivElement | null) => {
    if (element)
      Object.defineProperties(element, {
        clientHeight: { value: 100, configurable: true },
        scrollHeight: { value: height, configurable: true },
      });
    box.current = element;
  };
  return <div ref={measured} role="log" onScroll={onScroll} />;
}

/** The user scrolls the box to `top`. */
const scrollTo = (top: number) => fireEvent.scroll(screen.getByRole("log"), { target: { scrollTop: top } });

test("the box stays at its end as it grows", () => {
  const { rerender } = render(<Box id="a" height={500} />);
  scrollTo(390); // near enough

  rerender(<Box id="a" height={900} />);

  expect(screen.getByRole("log").scrollTop).toBe(900);
});

test("the box stays where the user scrolled up to", () => {
  const { rerender } = render(<Box id="a" height={500} />);
  scrollTo(200);

  rerender(<Box id="a" height={900} />);

  expect(screen.getByRole("log").scrollTop).toBe(200);
});

test("another conversation starts at its end again", () => {
  const { rerender } = render(<Box id="a" height={500} />);
  scrollTo(200);

  rerender(<Box id="b" height={700} />);
  rerender(<Box id="b" height={800} />);

  expect(screen.getByRole("log").scrollTop).toBe(800);
});
