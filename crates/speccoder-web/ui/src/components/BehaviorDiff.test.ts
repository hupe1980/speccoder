import { afterEach, expect, it, vi } from "vitest";
import { flushSync, mount, tick, unmount } from "svelte";
import BehaviorDiff, { type Readiness } from "./BehaviorDiff.svelte";
import { violations } from "../test/dom";
import { post } from "../lib/api";

vi.mock("../lib/api", () => ({ post: vi.fn() }));

let shown: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (shown) await unmount(shown);
  shown = undefined;
  document.body.replaceChildren();
  vi.resetAllMocks();
});

function open(project: string, tip = "1".repeat(40), feature = "001-demo", scenarios: { id: string; text: string }[] = [], base = "0".repeat(40), readiness: Readiness = { state: "ready", same_script: false }) {
  shown = mount(BehaviorDiff, { target: document.body, props: { project, feature, base, tip, scenarios, readiness } });
  flushSync();
  document.querySelector("details")!.open = true;
}

function submit() {
  const title = document.querySelector("input")!;
  title.value = "A public example";
  title.dispatchEvent(new Event("input", { bubbles: true }));
  flushSync();
  document.querySelector("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
}

it("restores the observation only for its project and labels changed pins without running again", async () => {
  // 136-behavior-diff/SR-003
  const arm = { commit: "a".repeat(40), blob: "b".repeat(40), output: { status: 0, stdout: "<example>", stderr: "" } };
  vi.mocked(post).mockResolvedValue({ observation: { same: true, base: arm, candidate: arm } });
  open("one");
  expect(post).not.toHaveBeenCalled();
  submit();
  await tick();
  await vi.waitFor(() => expect(document.body.textContent).toContain("Same for this input"));
  expect(document.querySelector("pre")?.textContent).toBe("<example>");
  expect(document.querySelector("example")).toBeNull();
  expect(await violations()).toEqual([]);
  await unmount(shown!);
  open("one", "2".repeat(40));
  expect(document.body.textContent).toContain("Stale observation");
  await unmount(shown!);
  open("two");
  expect(document.body.textContent).not.toContain("<example>");
  expect(post).toHaveBeenCalledTimes(1);
});

it("keeps a second submit from queuing work and reports an inconclusive result", async () => {
  // 136-behavior-diff/SR-003
  let finish!: (value: unknown) => void;
  vi.mocked(post).mockImplementation(() => new Promise(resolve => { finish = resolve; }));
  open("busy");
  submit();
  submit();
  expect(post).toHaveBeenCalledTimes(1);
  finish({ inconclusive: "Output varied between repeats." });
  await vi.waitFor(() => expect(document.body.textContent).toContain("Inconclusive"));
  expect(document.body.textContent).toContain("Output varied between repeats.");
});

function button(text: string) {
  const match = [...document.querySelectorAll("button")].find(el => el.textContent?.trim() === text);
  if (!match) throw Error(`Missing button ${text}`);
  return match;
}

function result(stdout: string, stderr = "", status = 0) {
  const arm = { commit: "a".repeat(40), blob: "b".repeat(40), output: { status, stdout, stderr } };
  return { observation: { same: true, base: arm, candidate: arm } };
}

async function pinFirst(input = "", wording?: string) {
  const field = document.querySelector("textarea")!;
  field.value = input;
  field.dispatchEvent(new Event("input", { bubbles: true }));
  vi.mocked(post).mockResolvedValue(result("first"));
  submit();
  await vi.waitFor(() => button("Pin this example"));
  button("Pin this example").click();
  flushSync();
  expect(document.body.textContent).toContain(wording ?? "Pinned example");
}

it("replays the original literal after another input and a revision, preserving the draft", async () => {
  // 137-review-replay/SR-001
  open("revisions");
  await pinFirst("  30\n");
  const field = document.querySelector("textarea")!;
  field.value = "distractor";
  field.dispatchEvent(new Event("input", { bubbles: true }));
  submit();
  await vi.waitFor(() => button("Replace pinned example"));
  await unmount(shown!);
  open("revisions", "2".repeat(40));
  expect(post).toHaveBeenCalledTimes(2);
  expect(document.querySelector("textarea")!.value).toBe("distractor");
  vi.mocked(post).mockResolvedValue(result("first", "new stderr"));
  button("Replay pinned example").click();
  await vi.waitFor(() => expect(document.body.textContent).toContain("Candidate output changed"));
  expect(post).toHaveBeenLastCalledWith("/api/behavior", expect.objectContaining({ input: "  30\n", tip: "2".repeat(40) }));
  expect(document.querySelector('[aria-label="Pinned candidate"]')?.textContent).toContain("first");
  expect(document.querySelector('[aria-label="Replayed candidate"]')?.textContent).toContain("new stderr");
  expect(document.querySelector("textarea")!.value).toBe("distractor");
  expect(document.body.textContent).toContain("Both candidates ran the same script.");
  expect(await violations()).toEqual([]);
});

it("isolates pins by project and feature and withholds replay when known wording changes", async () => {
  // 137-review-replay/SR-002
  const story = [{ id: "A public example", text: "Require a receipt" }];
  open("scoped", undefined, "f", story);
  await pinFirst("", "Require a receipt");
  for (const [project, feature] of [["different", "f"], ["scoped", "different"]] as const) {
    await unmount(shown!);
    open(project, undefined, feature);
    expect(document.querySelector('[aria-label="Pinned example"]')).toBeNull();
  }
  await unmount(shown!);
  open("scoped", "next", "f", [{ id: "A public example", text: "Receipt optional" }]);
  expect(button("Replay pinned example").disabled).toBe(true);
  expect(document.body.textContent).toContain("original scenario wording");
  expect(post).toHaveBeenCalledTimes(1);
});

it("keeps inconclusive replays retryable and drops a late response after unpin", async () => {
  // 137-review-replay/SR-003
  open("retry");
  await pinFirst();
  await unmount(shown!);
  open("retry", "new");
  vi.mocked(post).mockResolvedValue({ inconclusive: "Output varied" });
  button("Replay pinned example").click();
  await vi.waitFor(() => expect(document.body.textContent).toContain("Inconclusive replay"));
  expect(document.body.textContent).toContain("Output varied");
  let finish!: (value: unknown) => void;
  vi.mocked(post).mockImplementation(() => new Promise(resolve => { finish = resolve; }));
  button("Replay pinned example").click();
  button("Replay pinned example").click();
  expect(post).toHaveBeenCalledTimes(3);
  expect(post).toHaveBeenLastCalledWith("/api/behavior", expect.objectContaining({ input: "" }));
  button("Unpin").click();
  finish(result("late response"));
  await tick();
  expect(document.body.textContent).not.toContain("late response");
  expect(document.querySelector('[aria-label="Pinned example"]')).toBeNull();
});

it("labels unchanged candidate output and retires a replay when revisions move again", async () => {
  open("same");
  await pinFirst();
  await unmount(shown!);
  open("same", "two", undefined, [], "new base");
  expect(document.body.textContent).toContain("base revision has changed");
  button("Replay pinned example").click();
  await vi.waitFor(() => expect(document.body.textContent).toContain("Candidate output stayed the same"));
  await unmount(shown!);
  open("same", "three");
  expect(document.body.textContent).toContain("Stale replay");
  expect(button("Replay pinned example").disabled).toBe(false);
  expect(post).toHaveBeenCalledTimes(2);
});

it("shows a revision-specific reason before accepting any input or running code", () => {
  // 138-review-evidence/SR-001
  open("missing", undefined, undefined, [], undefined, { state: "unavailable", reason: "Candidate: examples/behavior.sh is missing." });
  expect(document.body.textContent).toContain("Candidate: examples/behavior.sh is missing.");
  expect(document.querySelector("form")).toBeNull();
  expect(post).not.toHaveBeenCalled();
});

it("retains a pinned observation when the candidate loses the program", async () => {
  open("lost-program");
  await pinFirst();
  await unmount(shown!);
  open("lost-program", "next", undefined, [], undefined, { state: "unavailable", reason: "Candidate: examples/behavior.sh is missing." });
  expect(document.querySelector("summary")?.textContent).toBe("Example unavailable");
  expect(button("Replay pinned example").disabled).toBe(true);
  expect(document.body.textContent).toContain("Stale observation");
  expect(document.body.textContent).toContain("Pinned example");
  expect(post).toHaveBeenCalledTimes(1);
});

it("identifies identical program contents before the first run", () => {
  open("same-program", undefined, undefined, [], undefined, { state: "ready", same_script: true });
  expect(document.body.textContent).toContain("Both revisions contain the same script.");
  expect(document.body.textContent).toContain("Other project files are outside this comparison.");
  expect(document.querySelector("form")).not.toBeNull();
  expect(post).not.toHaveBeenCalled();
});
