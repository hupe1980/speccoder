// Feedback between projects: what this project asks with each item's
// status, a prepared issue for a project only on GitHub, and what others
// ask of it — taken up, recorded as a bug, or declined with a reason.

import { afterEach, describe, expect, it, vi } from "vitest";
import { flushSync, mount, unmount } from "svelte";
import { button, settle, type, violations } from "../test/dom";
import type { ThreadSummary } from "../lib/schema.gen";

const report = {
  upstreams: [
    { name: "agentplane", path: "/c/agentplane", outbox: "concepts/FEEDBACK_AGENTPLANE.md", exists: true, items: [
      { id: "AP-43", title: "a stop that halts without unwinding", text: "Ask: a halt.", digest: "1", status: { state: "fixed", commit: "3b2c1f0", by_agent: true }, changed: false },
      { id: "AP-44", title: "journal export", text: "As JSON.", digest: "2", status: { state: "not_seen" }, changed: false },
    ] },
    { name: "procage", repo: "you/procage", outbox: ".speccoder/outbox/procage.md", exists: true, items: [
      { id: "FB-1", title: "a proxy for the network", text: "Allow hosts.", digest: "3", status: { state: "not_seen" }, changed: false },
    ] },
  ],
  requests: [
    { source: "web", path: "/c/web", id: "AP-1", title: "retry on 429", text: "Please retry.", digest: "4", status: { state: "not_seen" }, changed: false },
  ],
};
const host = vi.hoisted(() => ({
  app: { job: null, project: { name: "speccoder" }, newFeature: null as unknown, bugSheet: null as unknown, pendingFeedback: null as unknown, toast: vi.fn(), selectFeature: vi.fn(), selectTask: vi.fn(), view: "" },
  get: vi.fn(),
  post: vi.fn(async () => ({ ok: true })),
}));
vi.mock("../lib/app.svelte", () => ({ app: host.app }));
vi.mock("../lib/api", async (actual) => ({ ...(await actual<typeof import("../lib/api")>()), get: host.get, post: host.post }));

import Feedback from "./Feedback.svelte";

let shown: ReturnType<typeof mount> | null = null;
afterEach(() => {
  if (shown) unmount(shown);
  shown = null;
  document.body.innerHTML = "";
  vi.clearAllMocks();
});

describe("Feedback", () => {
  it("shows each item's status and offers a prepared issue only for a project on GitHub", async () => {
    host.get.mockResolvedValue({ status: "ok", message: "", data: report });
    shown = mount(Feedback, { target: document.body });
    await settle();
    const text = document.body.textContent ?? "";
    for (const s of ["Asked of agentplane", "Fix reported at 3b2c1f0 by an agent", "Awaiting decision", "Asked of procage", "Asked of this project"]) expect(text).toContain(s);
    // agentplane is local without a repo: no issue to prepare; its fixed item can be withdrawn.
    expect(document.querySelectorAll("li")[0]!.textContent).not.toContain("Open on GitHub");
    expect(document.querySelectorAll("li")[0]!.textContent).toContain("Withdraw request");
    expect(button(/Open on GitHub/)).toBeTruthy();
    expect(await violations()).toEqual([]);
  });

  it("files an issue only after showing exactly what is sent", async () => {
    host.get.mockImplementation(async (url: string) =>
      url.startsWith("/api/feedback/prepared") ? { ok: true, prepared: { repo: "you/procage", title: "a proxy for the network", body: "Allow hosts.\n\n---\n_From speccoder_", url: "https://github.com/you/procage/issues/new" } } : { status: "ok", message: "", data: report });
    host.post.mockResolvedValue({ ok: true, number: 57, url: "https://github.com/you/procage/issues/57" } as never);
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/File Issue/).click();
    await settle();
    expect(document.querySelector('[role="dialog"]')?.textContent).toContain("Allow hosts.");
    expect(host.post).not.toHaveBeenCalled();
    button("File Issue").click();
    await settle();
    expect(host.post).toHaveBeenCalledWith("/api/feedback/issue", { upstream: "procage", id: "FB-1" });
  });

  it("takes a request up as a spec, or declines it with a reason", async () => {
    host.get.mockResolvedValue({ status: "ok", message: "", data: report });
    shown = mount(Feedback, { target: document.body });
    await settle();
    button("Start a Spec").click();
    // The asking project's words, quoted; decided only when the sheet is submitted.
    expect((host.app.newFeature as { text: string }).text).toContain("web asks (AP-1), in its own words:\n\n> Please retry.");
    expect(host.app.pendingFeedback).toEqual({ source: "/c/web", id: "AP-1", decision: "taken_up" });
    expect(host.post).not.toHaveBeenCalled();
    button("Decline…").click();
    flushSync();
    expect(button("Decline").disabled).toBe(true);
    type(document.querySelector<HTMLInputElement>("input[aria-label='Why it is declined']")!, "out of scope");
    button("Decline").click();
    await settle();
    expect(host.post).toHaveBeenLastCalledWith("/api/feedback/decide", { source: "/c/web", id: "AP-1", decision: "declined", reason: "out of scope" });
  });

  const summary: ThreadSummary = { handle: "edge-123", revision: "rev1", pending_for: ["source"], peer_available: true, problem: null, last_observed_at: 1700000000 };
  const question = { id: "q1", author: "target", kind: "question", text: "Which input? <b>[redacted:TEST_KEY]</b>", parent: null, revision: "rev1", at: 1700000000, sequence: 1, operation_id: "q1-op" };
  const thread = { summary, source: "/c/app", target: "/c/agentplane", request: report.upstreams[0]!.items[0], messages: [question], next_cursor: null };
  function withThreads(current = summary) {
    return {
      upstreams: [{ ...report.upstreams[0], items: [{ ...report.upstreams[0]!.items[0], thread: current }] }],
      requests: [{ ...report.requests[0], thread: { ...current, handle: "incoming-123" } }],
    };
  }

  it("shows a peer's quoted question as text and retries the same answer after a dropped acknowledgement", async () => {
    host.get.mockImplementation(async (url: string) => url.startsWith("/api/feedback/thread")
      ? { ok: true, thread } : { status: "ok", data: withThreads() });
    host.post.mockRejectedValueOnce(new Error("Connection dropped")).mockResolvedValueOnce({ ok: true });
    shown = mount(Feedback, { target: document.body });
    await settle();
    expect(document.body.textContent).toContain("Waiting for this project");
    button(/AP-43/).click();
    await settle();
    expect(document.body.textContent).toContain(question.text);
    expect(document.querySelector(".conversation b")).toBeNull();
    expect(host.post).not.toHaveBeenCalled();
    button("Answer").click();
    flushSync();
    type(document.querySelector("textarea")!, "The empty byte slice.");
    button("Send answer").click();
    await settle();
    expect(document.querySelector('[role="alert"]')?.textContent).toContain("Connection dropped");
    const first = host.post.mock.calls[0];
    expect(first).toEqual(["/api/feedback/reply", { handle: "edge-123", revision: "rev1", parent: "q1", kind: "answer", text: "The empty byte slice.", operation_id: expect.any(String) }]);
    button("Send answer").click();
    await settle();
    expect(host.post.mock.calls[1]).toEqual(first);
    expect(document.querySelector("textarea")?.value).toBe("");
  });

  it("asks the requesting project a question through the local host and pages an existing conversation", async () => {
    host.get.mockImplementation(async (url: string) => {
      if (!url.startsWith("/api/feedback/thread")) return { status: "ok", data: withThreads() };
      return { ok: true, thread: url.includes("cursor=")
        ? { ...thread, messages: [{ ...question, id: "q2", text: "Second question" }] }
        : { ...thread, summary: { ...summary, handle: "incoming-123" }, next_cursor: "page2" } };
    });
    host.post.mockResolvedValue({ ok: true });
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/web · AP-1/).click();
    await settle();
    button("Load more messages").click();
    await settle();
    expect(document.body.textContent).toContain("Second question");
    expect(document.querySelectorAll(".conversation ol li")).toHaveLength(2);
    expect(host.get).toHaveBeenCalledWith("/api/feedback/thread?handle=incoming-123&cursor=page2");
    type(document.querySelector("textarea")!, "Which version is installed?");
    button("Send question").click();
    await settle();
    expect(host.post).toHaveBeenCalledWith("/api/feedback/reply", expect.objectContaining({ handle: "incoming-123", revision: "rev1", parent: null, kind: "question" }));
    expect(await violations()).toEqual([]);
  });

  it("distinguishes requests from projects with the same name and item ID", async () => {
    const incoming = withThreads().requests[0]!;
    const other = { ...incoming, path: "/partner/web", thread: { ...incoming.thread, handle: "other-web" } };
    host.get.mockImplementation(async (url: string) => url.startsWith("/api/feedback/thread")
      ? { ok: true, thread } : { status: "ok", data: { upstreams: [], requests: [incoming, other] } });
    shown = mount(Feedback, { target: document.body });
    await settle();
    expect(button(/\/c\/web · AP-1/)).toBeTruthy();
    button(/\/partner\/web · AP-1/).click();
    await settle();
    expect(host.get).toHaveBeenCalledWith("/api/feedback/thread?handle=other-web");
    expect(host.get).not.toHaveBeenCalledWith("/api/feedback/thread?handle=incoming-123");
  });

  it("shows stale peer state and keeps writes disabled while the peer cannot be read", async () => {
    const stale = { ...summary, peer_available: false, problem: "Library checkout unavailable" };
    host.get.mockImplementation(async (url: string) => url.startsWith("/api/feedback/thread")
      ? { ok: true, thread: { ...thread, summary: stale } } : { status: "ok", data: withThreads(stale) });
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/AP-43/).click();
    await settle();
    expect(document.body.textContent).toContain("Status may be stale");
    expect(document.body.textContent).toContain("Library checkout unavailable · Last observed");
    expect(button("Send question").disabled).toBe(true);
    expect(host.post).not.toHaveBeenCalled();
  });

  it("binds a legacy local request only when its source chooses Start conversation", async () => {
    host.get.mockResolvedValue({ status: "ok", data: report });
    host.post.mockResolvedValue({ ok: true });
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/AP-43/).click();
    await settle();
    expect(host.post).not.toHaveBeenCalled();
    button("Start conversation").click();
    await settle();
    expect(host.post).toHaveBeenCalledWith("/api/feedback/bind", { upstream: "agentplane", id: "AP-43", digest: "1" });
  });
  const view = { input_key: "check-A", unit: "001-parser", task: "T001", scenario: "US1-1", assertion: "empty_input",
    source_commit: "a".repeat(40), baseline_commit: "b".repeat(40), candidate: "c".repeat(40),
    max_seconds: 120, max_runs: 4, adoption: "b".repeat(40), state: "ready", receipt: null };
  const receipt = { input_key: view.input_key, scenario: view.scenario, assertion: view.assertion, source_commit: view.source_commit,
    baseline_commit: view.baseline_commit, candidate: view.candidate, verdict: "confirmed",
    observations: ["assertion_failed", "assertion_failed", "passed", "passed"], reason: null };

  function withProposal(preview: () => unknown, receipts: unknown[] = []) {
    host.get.mockImplementation(async (url: string) => {
      if (url.startsWith("/api/feedback/recheck?")) return {ok: true, recheck: preview()};
      if (url.startsWith("/api/feedback/thread?")) return {ok: true, thread: {
        ...thread, status: {state: "fixed", commit: view.candidate}, recheck_attached: true, rechecks: receipts,
      }};
      return {status: "ok", data: withThreads()};
    });
  }

  it("previews only on request, sends the displayed input key and keeps adoption separate from a confirmed check", async () => {
    withProposal(() => view);
    host.post.mockResolvedValueOnce({ok: true, recheck: {...view, state: "completed", receipt, evidence_dir: "/local/receipts/check-A"}} as never);
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/AP-43/).click();
    await settle();
    expect(host.get.mock.calls.some(([url]) => url.includes("/api/feedback/recheck"))).toBe(false);
    button("Check in app").click();
    await settle();
    expect(host.get).toHaveBeenCalledWith("/api/feedback/recheck?handle=edge-123");
    expect(document.body.textContent).toContain("4 runs · 120 seconds total");
    expect(document.body.textContent).toContain("US1-1 · empty_input");
    expect(host.post).not.toHaveBeenCalled();
    button("Run comparison").click();
    await settle();
    expect(host.post).toHaveBeenCalledWith("/api/feedback/recheck", {handle: "edge-123", mode: "run", input_key: view.input_key});
    expect(document.body.textContent).toContain("Confirmed for this assertion");
    expect(document.body.textContent).toContain("failed · failed");
    expect(document.body.textContent).toContain("passed · passed");
    expect(document.body.textContent).toContain("Adopt the candidate locally");
    expect(document.body.textContent).toContain("/local/receipts/check-A");
    expect(host.app.selectTask).not.toHaveBeenCalled();
    expect(await violations()).toEqual([]);
  });

  it("requires an explicit retry after interruption and a fresh preview after a stale key", async () => {
    withProposal(() => ({...view, state: "interrupted"}));
    host.post.mockResolvedValueOnce({ok: false, error: "Preview is stale"} as never);
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/AP-43/).click();
    await settle();
    button("Check in app").click();
    await settle();
    expect(host.post).not.toHaveBeenCalled();
    button("Retry comparison").click();
    await settle();
    expect(host.post).toHaveBeenCalledWith("/api/feedback/recheck", {handle: "edge-123", mode: "retry", input_key: view.input_key});
    expect(document.body.textContent).toContain("Preview is stale");
    expect(document.body.textContent).not.toContain("Retry comparison");
    expect(button("Check in app")).toBeTruthy();
  });

  it("renders a bounded producer receipt without exposing consumer actions or executing a check", async () => {
    withProposal(() => view, [{...receipt, verdict: "inconclusive", reason: "Build <b>failed</b>"}]);
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/web · AP-1/).click();
    await settle();
    expect(document.querySelector('[aria-label="Engine receipt"]')?.textContent).toContain("Build <b>failed</b>");
    expect(document.querySelector('[aria-label="Engine receipt"]')?.textContent).toContain("US1-1 · empty_input");
    expect(document.querySelector('[aria-label="Engine receipt"] b')).toBeNull();
    expect(document.body.textContent).not.toContain("Check in app");
    expect(host.get.mock.calls.some(([url]) => url.includes("/api/feedback/recheck"))).toBe(false);
    expect(host.post).not.toHaveBeenCalled();
  });

  it("merges paged engine receipts by input key while preserving earlier messages and observations", async () => {
    const earlier = {...receipt, input_key: "check-old", verdict: "still_failing"};
    host.get.mockImplementation(async (url: string) => {
      if (!url.startsWith("/api/feedback/thread?")) return {status: "ok", data: withThreads()};
      const next = url.includes("cursor=");
      return {ok: true, thread: {...thread, recheck_attached: true, messages: next ? [] : [question],
        rechecks: next ? [earlier, receipt] : [earlier], next_cursor: next ? null : "more"}};
    });
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/web · AP-1/).click();
    await settle();
    button("Load more entries").click();
    await settle();
    expect(document.querySelectorAll('[aria-label="Engine receipt"]')).toHaveLength(2);
    expect(document.body.textContent).toContain(question.text);
    expect(document.body.textContent).toContain("Still failing");
    expect(document.body.textContent).toContain("Confirmed for this assertion");
    expect(host.post).not.toHaveBeenCalled();
  });

  it("rechecks the current adoption before opening the ordinary task and refuses a superseded handoff", async () => {
    let adoption = view.candidate;
    withProposal(() => ({...view, adoption, receipt, state: "completed"}), [receipt]);
    shown = mount(Feedback, { target: document.body });
    await settle();
    button(/AP-43/).click();
    await settle();
    button("Check in app").click();
    await settle();
    adoption = view.baseline_commit;
    button("Open T001 to continue").click();
    await settle();
    expect(host.app.selectTask).not.toHaveBeenCalled();
    expect(document.body.textContent).toContain("adopted revision changed");
    adoption = view.candidate;
    button("Check in app").click();
    await settle();
    button("Open T001 to continue").click();
    await settle();
    expect(host.app.selectFeature).toHaveBeenCalledWith("001-parser");
    expect(host.app.selectTask).toHaveBeenCalledWith("T001");
    expect(host.post).not.toHaveBeenCalled();
  });

});
