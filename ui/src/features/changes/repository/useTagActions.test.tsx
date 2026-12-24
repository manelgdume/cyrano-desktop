import { within } from "@testing-library/react";
import { backend, sent } from "@/test/backend";
import { answer, choose, openChanges, pickIn, press, projectFolder } from "@/test/sourceControl";

test("a tag with a blank message has only its name", async () => {
  const panel = await openChanges();

  await pickIn(panel, "Tags", "Create tag…");
  await answer("Create tag", "v2");
  await press("Message of the tag", "Create tag");

  await within(panel).findByText("Tag v2 created.");
  expect(sent("changeTagCommand")).toEqual([
    { ...projectFolder, action: { type: "create", name: "v2", message: null } },
  ]);
});

test("a tag of the only remote is deleted there once confirmed", async () => {
  const panel = await openChanges();
  backend.tags.push({ name: "v1", summary: "first" });

  await pickIn(panel, "Tags", "Delete remote tag…");
  await choose("Delete remote tag", "v1");
  await press("Delete v1 from origin?", "Delete tag");

  await within(panel).findByText("Tag v1 deleted.");
  expect(sent("listTagsCommand")).toEqual([{ ...projectFolder, remote: "origin" }]);
  expect(sent("changeTagCommand")).toEqual([
    { ...projectFolder, action: { type: "delete_remote", remote: "origin", name: "v1" } },
  ]);
});
