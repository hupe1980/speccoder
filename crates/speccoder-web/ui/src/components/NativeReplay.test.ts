import { afterEach, expect, it, vi } from "vitest";
import { flushSync, mount, unmount } from "svelte";
import NativeReplay from "./NativeReplay.svelte";
import { post } from "../lib/api";
import { violations } from "../test/dom";

vi.mock("../lib/api", () => ({ post: vi.fn() }));

const props = {
  feature: "001-parser", base: "a".repeat(40), tip: "b".repeat(40),
  choices: [{ requirement: "US1", manifest: "digest", path: "tests/contract.rs" }],
};
let component: ReturnType<typeof mount>;

afterEach(async () => {
  await unmount(component);
  document.body.replaceChildren();
  vi.resetAllMocks();
});

it("runs only on an explicit click and shows both observed outcomes", async () => {
  // 139-native-replay/SR-002
  component = mount(NativeReplay, { target: document.body, props });
  document.querySelector("details")!.open = true;
  expect(post).not.toHaveBeenCalled();
  let finish!: (value: unknown) => void;
  vi.mocked(post).mockImplementation(() => new Promise(resolve => { finish = resolve; }));
  const run = document.querySelector("button")!;
  run.click();
  run.click();
  flushSync();
  expect(post).toHaveBeenCalledTimes(1);
  expect(post).toHaveBeenCalledWith("/api/native-replay", { feature: props.feature, base: props.base, tip: props.tip, ...props.choices[0] });
  expect(run.disabled).toBe(true);
  finish({ observation: { assertion: "empty_input", test_sha256: "sha256:example",
    base: { commit: props.base, executed: 1, outcome: "assertion_failed", position: "5:3" },
    candidate: { commit: props.tip, executed: 1, outcome: "passed", position: null } } });
  await vi.waitFor(() => expect(document.body.textContent).toContain("empty_input"));
  expect(document.body.textContent).toContain("Assertion failed");
  expect(document.body.textContent).toContain("Passed");
  expect(await violations()).toEqual([]);
});

it("displays an inconclusive reason without a passing result and allows retry", async () => {
  component = mount(NativeReplay, { target: document.body, props });
  vi.mocked(post).mockResolvedValue({ inconclusive: "No matching libtest assertion." });
  const button = document.querySelector("button")!;
  button.click();
  await vi.waitFor(() => expect(document.body.textContent).toContain("No matching libtest assertion."));
  expect(document.body.textContent).not.toContain("Passed");
  expect(button.disabled).toBe(false);
});
