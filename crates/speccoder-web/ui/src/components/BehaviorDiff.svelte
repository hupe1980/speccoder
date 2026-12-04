<script module lang="ts">
  export type Readiness = { state: "ready"; same_script: boolean } | { state: "unavailable"; reason: string };
  type Output = { status: number; stdout: string; stderr: string };
  type Arm = { commit: string; blob: string; output: Output };
  type Comparison = { same: boolean; stale?: boolean; base: Arm; candidate: Arm };
  type Response = { observation?: Comparison; inconclusive?: string; error?: string };
  type Saved = { project: string; feature: string | null; base: string; tip: string; input: string; scenario: string; wording: string | null; response: Response };
  // These observations live only for this page session.
  let saved = $state.raw<Saved | null>(null);
  type Pin = { original: Saved; replay: Saved | null };
  let pin = $state.raw<Pin | null>(null);
  let busy = $state(false);

  function sameOutput(a: Output, b: Output) {
    return a.status === b.status && a.stdout === b.stdout && a.stderr === b.stderr;
  }
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { post } from "../lib/api";

  let { project, feature, base, tip, readiness, onreview, scenarios = [] }: { readiness: Readiness; onreview?: () => void; scenarios?: { id: string; text: string }[]; project: string; feature: string | null; base: string; tip: string } = $props();
  let last = $derived(saved?.project === project && saved?.feature === feature ? saved : null);
  let scenario = $state("");
  let input = $state("");
  let activePin = $derived(pin?.original.project === project && pin.original.feature === feature ? pin : null);
  let wordingChanged = $derived(activePin && activePin.original.wording !== null &&
    !scenarios.some(item => item.id === activePin!.original.scenario && item.text === activePin!.original.wording));
  let replay = $derived(activePin?.replay);
  let replayStale = $derived(replay && (replay.base !== base || replay.tip !== tip || replay.response.observation?.stale));
  let originalHere = $derived(activePin?.original.base === base && activePin.original.tip === tip);
  let canReplay = $derived(readiness.state === "ready" && activePin && !originalHere && !wordingChanged &&
    (!replay?.response.observation || replayStale));
  let error = $state("");
  let stale = $derived(last && (last.response.observation?.stale || last.base !== base || last.tip !== tip));
  onMount(() => {
    if (last) {
      scenario = last.scenario;
      input = last.input;
    }
  });

  async function compare(target: Pin | null) {
    if (busy || readiness.state !== "ready" || (target ? target !== activePin || !canReplay : !scenario.trim())) return;
    const label = target?.original.scenario ?? scenario.trim();
    const wording = target ? target.original.wording : scenarios.find(item => item.id === label)?.text ?? null;
    const request = { feature, base, tip, scenario: label, input: target?.original.input ?? input };
    const scope = project;
    busy = true;
    error = "";
    try {
      let response: Response;
      try {
        response = await post<Response>("/api/behavior", request);
      } catch (e) {
        response = { error: e instanceof Error ? e.message : "Could not reach the project." };
      }
      const result = { project: scope, ...request, wording, response };
      if (target) {
        if (pin === target) pin = { original: target.original, replay: result };
      } else if (response.error) {
        error = response.error;
      } else {
        saved = result;
      }
    } finally {
      busy = false;
    }
  }

  function run(event: SubmitEvent) {
    event.preventDefault();
    void compare(null);
  }
</script>

{#snippet armOutput(label: string, arm: Arm)}
  <section aria-label={label}>
    <strong>{label}</strong> <code title={arm.commit}>{arm.commit.slice(0, 10)}</code>
    <p>Exit {arm.output.status} · script <code title={arm.blob}>{arm.blob.slice(0, 10)}</code></p>
    <pre>{arm.output.stdout || "(no stdout)"}</pre>
    {#if arm.output.stderr}<p>stderr</p><pre>{arm.output.stderr}</pre>{/if}
  </section>
{/snippet}

<details class="behavior">
  <summary>{readiness.state === "ready" ? "Try an example" : "Example unavailable"}</summary>
  {#if readiness.state === "unavailable"}
    <p>{readiness.reason}</p>
    {#if onreview}<button class="btn small" onclick={onreview}>Open feature review</button>{/if}
  {:else}
    <form onsubmit={run}>
      <p>Only <code>examples/behavior.sh</code> runs, twice per revision with one public argument. Other project files are outside this comparison.</p>
      {#if readiness.same_script}<p>Both revisions contain the same script.</p>{/if}
      <label>Scenario <input list="behavior-scenarios" bind:value={scenario} maxlength="160" required placeholder="e.g. Duplicate words" /></label>
      <datalist id="behavior-scenarios">
        {#each scenarios as item}<option value={item.id}>{item.text}</option>{/each}
      </datalist>
      {#if scenarios.some((s) => s.id === scenario)}
        <p>{scenarios.find((s) => s.id === scenario)?.text}</p>
      {/if}
      <label>Public input <textarea bind:value={input} maxlength="4096" rows="2"></textarea></label>
      <button class="btn small" disabled={busy || !scenario.trim()}>{busy ? "Comparing…" : "Compare behavior"}</button>
    </form>
  {/if}
  <div>
    {#if error}<p role="status">{error}</p>{/if}
    {#if last}
      {@const observation = last.response.observation}
      <h4 aria-live="polite">{stale ? "Stale observation" : observation ? (observation.same ? "Same for this input" : "Different for this input") : "Inconclusive"}</h4>
      <p>{last.scenario} · <code>{last.input || "(empty input)"}</code></p>
      {#if stale}<p>The revisions have changed since this example ran.</p>{/if}
      {#if last.response.inconclusive}<p>{last.response.inconclusive}</p>{/if}
      {#if observation}
        {#if stale && observation.base.blob === observation.candidate.blob}<p>Both observed revisions contained the same script.</p>{/if}
        <div class="arms">
          {@render armOutput("Base", observation.base)}
          {@render armOutput("Candidate", observation.candidate)}
        </div>
        {#if !stale && activePin?.original !== last}
          <button class="btn small" disabled={busy} onclick={() => { if (last) pin = { original: last, replay: null }; }}>
            {activePin ? "Replace pinned example" : "Pin this example"}
          </button>
        {/if}
      {/if}
    {/if}
  </div>
  {#if activePin && activePin.original.response.observation}
    {@const original = activePin.original}
    {@const previous = activePin.original.response.observation.candidate}
    <section class="pinned" aria-label="Pinned example">
      <h4>Pinned example</h4>
      <p>{original.scenario} · <code>{original.input || "(empty input)"}</code></p>
      {#if original.wording !== null}<p>{original.wording}</p>{/if}
      {#if wordingChanged}<p>The original scenario wording is unavailable or has changed. Check the current scenario before pinning another example.</p>
      {:else if originalHere}<p>Replay becomes available when the revisions change.</p>{/if}
      {#if original.base !== base}<p>The base revision has changed since this example was pinned.</p>{/if}
      <div class="actions">
        <button class="btn small" disabled={busy || !canReplay} onclick={() => compare(activePin)}>Replay pinned example</button>
        <button class="btn small" onclick={() => { pin = null; }}>Unpin</button>
      </div>
      {#if replay}
        <p role="status">{replayStale ? "Stale replay" : wordingChanged ? "Scenario changed" : !replay.response.observation ? "Inconclusive replay" :
          sameOutput(previous.output, replay.response.observation.candidate.output) ? "Candidate output stayed the same" : "Candidate output changed"}</p>
        {#if replay.response.error || replay.response.inconclusive}<p>{replay.response.error ?? replay.response.inconclusive}</p>{/if}
        {#if replay.response.observation?.candidate.blob === previous.blob}<p>Both candidates ran the same script. Changes in other project files were outside this replay.</p>{/if}
        <div class="arms">
          {@render armOutput("Pinned candidate", previous)}
          {#if replay.response.observation}{@render armOutput("Replayed candidate", replay.response.observation.candidate)}{/if}
        </div>
      {/if}
    </section>
  {/if}
</details>

<style>
  .behavior { padding: .65rem .85rem; margin-bottom: .75rem; background: var(--surface-2); border: 1px solid var(--border); border-radius: 6px; }
  summary { cursor: pointer; font-weight: 600; }
  form, label { display: grid; gap: .35rem; }
  form { gap: .6rem; }
  form button { justify-self: start; }
  input, textarea { font: inherit; max-width: 100%; }
  .arms { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr)); gap: .8rem; }
  .pinned { border-top: 1px solid var(--border); margin-top: .75rem; }
  .actions { display: flex; flex-wrap: wrap; gap: .5rem; }
  section { min-width: 0; }
  pre { white-space: pre-wrap; overflow-wrap: anywhere; max-height: 15rem; overflow: auto; }
</style>
