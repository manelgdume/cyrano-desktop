import { confirm, useConfirm } from "./confirm";

const question = { title: "Delete it?", body: "It is lost.", action: "Delete" };

test.each([true, false])("the answer %s goes to who asked", async (yes) => {
  const answer = confirm(question);
  expect(useConfirm.getState().asked).toMatchObject(question);

  useConfirm.getState().asked!.answer(yes);

  expect(await answer).toBe(yes);
  expect(useConfirm.getState().asked).toBeNull();
});

test("a new question answers no to the one before", async () => {
  const first = confirm(question);

  void confirm({ ...question, title: "Stop it?" });

  expect(await first).toBe(false);
  expect(useConfirm.getState().asked?.title).toBe("Stop it?");
});
