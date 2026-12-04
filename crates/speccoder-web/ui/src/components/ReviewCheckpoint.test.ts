import { afterEach, expect, it, vi } from "vitest";
import { flushSync, mount, unmount } from "svelte";
import ReviewCheckpoint from "./ReviewCheckpoint.svelte";
import { get } from "../lib/api";

vi.mock("../lib/api", async (orig) => ({ ...await orig<typeof import("../lib/api")>(), get: vi.fn() }));
const base = "1".repeat(40);
const first = "2".repeat(40);
const next = "3".repeat(40);
let panel: ReturnType<typeof mount> | undefined;
const open = (tip: string, project = "/p", feature = "001-a", fork = base) => {
  panel = mount(ReviewCheckpoint, { target: document.body, props: { project, feature, base: fork, tip, refresh: vi.fn() } });
  flushSync();
};
const close = async () => { if (panel) await unmount(panel); panel = undefined; };
const click = (name: string) => {
  const button = [...document.querySelectorAll("button")].find(b => b.textContent.trim() === name);
  expect(button).toBeDefined();
  button!.click();
};
afterEach(async () => { await close(); document.body.replaceChildren(); sessionStorage.clear(); vi.clearAllMocks(); });

it("keeps an explicit checkpoint across views, scopes it and refuses a changed fork", async () => {
  // 140-review-checkpoint/SR-003
  open(first);
  click("Save current candidate");
  await vi.waitFor(() => expect(document.body.textContent).toContain("at the saved candidate"));
  await close();
  open(next, "/other");
  expect(document.body.textContent).toContain("Save current candidate");
  await close();
  open(next, "/p", "002-b");
  expect(document.body.textContent).toContain("Save current candidate");
  await close();
  open(next, "/p", "001-a", "4".repeat(40));
  await vi.waitFor(() => expect(document.body.textContent).toContain("fork point changed"));
  expect(get).not.toHaveBeenCalled();
  await close();
  vi.mocked(get).mockResolvedValue({ delta: { checkpoint: first, tip: next, files: 0, patch: "", cut: false } });
  open(next);
  await vi.waitFor(() => expect(document.body.textContent).toContain("identical file contents"));
  expect(vi.mocked(get).mock.calls[0]?.[0]).toContain("checkpoint=" + first);
  click("Move checkpoint here");
  await vi.waitFor(() => expect(document.body.textContent).toContain("at the saved candidate"));
});

it("discards a late reply when the checkpoint was cleared", async () => {
  // 140-review-checkpoint/SR-003
  open(first);
  click("Save current candidate");
  await close();
  let resolve!: (reply: unknown) => void;
  vi.mocked(get).mockImplementation(() => new Promise(r => { resolve = r; }));
  open(next);
  await vi.waitFor(() => expect(get).toHaveBeenCalledTimes(1));
  click("Clear checkpoint");
  resolve({ unavailable: "obsolete result" });
  await vi.waitFor(() => expect(document.body.textContent).toContain("Save current candidate"));
  expect(document.body.textContent).not.toContain("obsolete result");
  expect(sessionStorage.length).toBe(0);
});

it("reports an outdated response instead of rendering another candidate's patch", async () => {
  open(first);
  click("Save current candidate");
  await close();
  vi.mocked(get).mockResolvedValue({ delta: {
    checkpoint: first, tip: first, files: 1, patch: "different candidate", cut: false,
  } });
  open(next);
  await vi.waitFor(() => expect(document.body.textContent).toContain("revisions changed"));
  expect(document.body.textContent).not.toContain("different candidate");
});

it("keeps a usable view and explains when the browser cannot save it", async () => {
  open(first);
  vi.stubGlobal("sessionStorage", { getItem() { return null; }, setItem() { throw Error("Unavailable"); } });
  try {
    click("Save current candidate");
    await vi.waitFor(() => expect(document.body.textContent).toContain("until you leave this view"));
    expect(document.body.textContent).toContain("at the saved candidate");
  } finally { vi.unstubAllGlobals(); }
});
