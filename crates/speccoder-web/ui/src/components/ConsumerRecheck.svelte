<script lang="ts">
  import { app } from "../lib/app.svelte";
  import { get, post, q } from "../lib/api";
  import type { RecheckReceipt, RecheckView } from "../lib/schema.gen";

  let { handle, canCheck, candidate, receipts, onchanged }: {
    handle: string;
    canCheck: boolean;
    candidate: string | null;
    receipts: RecheckReceipt[];
    onchanged: () => void;
  } = $props();

  let view = $state<RecheckView | null>(null);
  let busy = $state<"preview" | "run" | "retry" | "continue" | null>(null);
  let error = $state("");
  let results = $derived(view?.receipt && !receipts.some((r) => r.input_key === view?.input_key)
    ? [...receipts, view.receipt] : receipts);
  const title = { confirmed: "Confirmed for this assertion", still_failing: "Still failing", inconclusive: "Inconclusive" };
  const observed = { passed: "passed", assertion_failed: "failed", inconclusive: "inconclusive" };
  const short = (commit: string) => commit.slice(0, 12);
  const adopted = (v: RecheckView) => v.receipt?.verdict === "confirmed" && v.adoption === v.candidate;
  type Response = { ok: boolean; recheck?: RecheckView; error?: string };

  async function act(mode: "preview" | "run" | "retry" | "continue") {
    if (!canCheck || busy) return;
    const key = view?.input_key;
    const preview = mode === "preview" || mode === "continue";
    if (!preview && !key) return;
    busy = mode;
    error = "";
    try {
      const result = preview
        ? await get<Response>(`/api/feedback/recheck${q({ handle })}`)
        : await post<Response>("/api/feedback/recheck", { handle, mode, input_key: key });
      if (!result.ok || !result.recheck) throw new Error(result.error ?? "Could not read the consumer check");
      view = result.recheck;
      if (mode === "continue") {
        if (key !== view.input_key || !adopted(view)) throw new Error("The inputs or adopted revision changed. Review the current comparison.");
        const { unit, task } = view;
        await app.selectFeature(unit);
        app.view = "board";
        await app.selectTask(task);
      } else if (!preview) {
        onchanged();
      }
    } catch (e) {
      // A stale key or lost response requires another preview before a submission.
      view = null;
      error = e instanceof Error ? e.message : "Could not read the consumer check";
    } finally {
      busy = null;
    }
  }
</script>

<section class="check" aria-label="Consumer check">
  <header><h4>Consumer check</h4>
    {#if canCheck}<button class="btn small" disabled={Boolean(busy)} onclick={() => void act("preview")}>{view ? "Refresh comparison" : "Check in app"}</button>{/if}
  </header>
  {#if error}<p class="problem" role="alert">{error}</p>{/if}
  {#if view && canCheck}
    <dl>
      <dt>Consumer</dt><dd><code title={view.source_commit}>{short(view.source_commit)}</code> · {view.unit} / {view.task}</dd>
      <dt>Dependency</dt><dd><code title={view.baseline_commit}>{short(view.baseline_commit)}</code> → <code title={view.candidate}>{short(view.candidate)}</code></dd>
      <dt>Scenario</dt><dd>{view.scenario} · <code>{view.assertion}</code></dd>
      <dt>Budget</dt><dd>Up to {view.max_runs} runs · {view.max_seconds} seconds total</dd>
    </dl>
    {#if view.evidence_dir}<details><summary>Local diagnostic logs</summary><code>{view.evidence_dir}</code></details>{/if}
    {#if view.state === "ready"}
      <button class="btn small primary" disabled={Boolean(busy)} onclick={() => void act("run")}>Run comparison</button>
    {:else if view.state === "interrupted"}
      <p>The previous comparison was interrupted.</p>
      <button class="btn small" disabled={Boolean(busy)} onclick={() => void act("retry")}>Retry comparison</button>
    {:else if view.state === "running"}
      <p role="status">Comparison in progress. Refresh to read its result.</p>
    {/if}
  {/if}
  {#if busy}<p class="muted" role="status">{busy === "run" || busy === "retry" ? "Running the consumer assertion in scratch checkouts…" : "Reading current inputs…"}</p>{/if}
  {#each results as r (r.input_key)}
    <article aria-label="Engine receipt">
      <strong class:confirmed={r.verdict === "confirmed"}>{title[r.verdict]}</strong>
      {#if (candidate && r.candidate !== candidate) || (view && r.input_key !== view.input_key)}<span class="muted"> · Earlier comparison</span>{/if}
      <p class="muted">Consumer engine · {r.scenario} · <code>{r.assertion}</code> at <code title={r.source_commit}>{short(r.source_commit)}</code></p>
      <dl>
        <dt>Baseline <code title={r.baseline_commit}>{short(r.baseline_commit)}</code></dt>
        <dd>{r.observations.slice(0, 2).map((x) => observed[x]).join(" · ") || "No observation"}</dd>
        <dt>Candidate <code title={r.candidate}>{short(r.candidate)}</code></dt>
        <dd>{r.observations.slice(2, 4).map((x) => observed[x]).join(" · ") || "No observation"}</dd>
      </dl>
      {#if r.reason}<p>{r.reason}</p>{/if}
      <details>
        <summary>Evidence identity</summary>
        <dl><dt>Input key</dt><dd><code>{r.input_key}</code></dd>
          <dt>Consumer</dt><dd><code>{r.source_commit}</code></dd>
          <dt>Baseline</dt><dd><code>{r.baseline_commit}</code></dd>
          <dt>Candidate</dt><dd><code>{r.candidate}</code></dd></dl>
      </details>
    </article>
  {/each}
  {#if canCheck && view?.receipt?.verdict === "confirmed"}
    {#if adopted(view)}
      <p>This checkout uses the confirmed candidate. Open the task to run its normal verification.</p>
      <button class="btn small" disabled={Boolean(busy)} onclick={() => void act("continue")}>Open {view.task} to continue</button>
    {:else}
      <p class="muted">{view.adoption ? `This checkout still uses ${short(view.adoption)}.` : "The current dependency revision could not be verified."} Adopt the candidate locally, then refresh.</p>
    {/if}
  {/if}
</section>

<style>
  .check { margin: 0.6rem 0; padding: 0.65rem 0.8rem; max-width: 42rem; border: 1px solid var(--border); border-radius: 7px; background: var(--surface); overflow-wrap: anywhere; }
  header { display: flex; align-items: center; flex-wrap: wrap; gap: 0.6rem; }
  h4 { margin: 0; font-size: 0.86rem; }
  p, dl { margin: 0.35rem 0; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 0.15rem 0.65rem; }
  dt, .muted { color: var(--muted); }
  dd { margin: 0; }
  article { border-top: 1px solid var(--separator); margin-top: 0.5rem; padding-top: 0.45rem; }
  .confirmed { color: var(--verified); }
  .problem { color: var(--attention); }
</style>
