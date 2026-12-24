import { EDGE, fitWithin, visibleTop, visibleWidth } from "./placement";

const panel = { start: 300, end: 800 };

test.each([
  ["what fits stays where it is, even against an edge", 300, 500, { start: 300, size: 500 }],
  ["what goes past the end moves back", 600, 320, { start: 800 - EDGE - 320, size: 320 }],
  ["what goes past the start moves in", 250, 320, { start: 300 + EDGE, size: 320 }],
  ["what is wider than the panel shrinks to it", 600, 900, { start: 300 + EDGE, size: 500 - 2 * EDGE }],
])("%s", (_name, start, size, expected) => {
  expect(fitWithin(start, size, panel)).toEqual(expected);
});

/** A panel with a menu in it, inside another that lets it show and one that cuts it. */
function menuInPanels(cutsAt: Partial<DOMRect>, showsAt: Partial<DOMRect>) {
  const panelAt = (rect: Partial<DOMRect>, overflow: string) => {
    const element = document.createElement("div");
    element.style.overflowX = overflow;
    element.style.overflowY = overflow;
    element.getBoundingClientRect = () => rect as DOMRect;
    return element;
  };
  const cuts = panelAt(cutsAt, "hidden");
  const shows = panelAt(showsAt, "visible");
  const menu = document.createElement("div");
  cuts.append(shows);
  shows.append(menu);
  return menu;
}

test("only the panels that cut what overflows them take from the window", () => {
  const menu = menuInPanels({ left: 100, right: 900, top: 40 }, { left: 200, right: 300, top: 90 });

  expect(visibleWidth(menu)).toEqual({ start: 100, end: 900 });
  expect(visibleTop(menu)).toBe(40);
});
