import { afterEach, expect, it, vi } from "vitest";
import { mount, unmount } from "svelte";
import { get } from "../lib/api";
import Tour from "./Tour.svelte";

vi.mock("../lib/api", async (load) => ({ ...await load<typeof import("../lib/api")>(), get: vi.fn() }));

const original = { feature: "001-example", task: "T001", commit: "a".repeat(40) };
const step = { kind: "requirement", title: "Requirement", body_markdown: "An observed requirement", source: "recorded" };
let component: ReturnType<typeof mount>;

afterEach(async () => {
  await unmount(component);
  document.body.replaceChildren();
  vi.clearAllMocks();
});

it.each([
  { match: true, record: original },
  { match: false, record: { ...original, commit: original.commit.slice(0, 10) } },
  { match: false, record: { ...original, feature: "002-other" } },
  { match: false, record: { ...original, task: "T002" } },
  { match: false, record: { ...original, commit: null } },
])("renders a Code tour only for the selected feature, task and full commit ($record)", async ({ record, match }) => {
  // 138-review-evidence/SR-002
  vi.mocked(get).mockResolvedValue({ data: { ...record, steps: [step] } });
  component = mount(Tour, { target: document.body, props: { feature: original.feature, task: original.task, expectedCommit: original.commit } });
  await vi.waitFor(() => expect(document.body.textContent).toContain(match ? step.body_markdown : "No matching task evidence"));
  expect(get).toHaveBeenCalledWith(`/api/tour?feature=001-example&task=T001&commit=${original.commit}`);
  expect(document.querySelector("ol") !== null).toBe(match);
});
