import { pickOne, promptText, useAsk } from "./ask";

const asked = () => useAsk.getState().asked;
const choices = { title: "Pick", placeholder: "", empty: "", choices: [] };

test("the answer goes to who asked, and the question leaves", async () => {
  const name = promptText({ title: "Name", action: "Save" });
  const question = asked();
  expect(question).toMatchObject({ type: "text", title: "Name" });

  if (question?.type === "text") question.answer("Ada");

  expect(await name).toBe("Ada");
  expect(asked()).toBeNull();
});

test("a new question dismisses the one before, and is another one", async () => {
  const name = promptText({ title: "Name", action: "Save" });
  const before = asked()!.id;

  const picked = pickOne(choices);

  expect(await name).toBeNull();
  expect(asked()).toMatchObject({ type: "choice", title: "Pick" });
  expect(asked()!.id).not.toBe(before);
  void promptText({ title: "Name", action: "Save" });
  expect(await picked).toBeNull();
});
