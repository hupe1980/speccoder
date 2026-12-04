<script module lang="ts">
  export interface NativeChoice { requirement: string; manifest: string; path: string }
  type Arm = { commit: string; executed: number; outcome: "passed" | "assertion_failed"; position: string | null };
  type Result = { assertion: string; test_sha256: string; base: Arm; candidate: Arm };
</script>

<script lang="ts">
  import { post } from "../lib/api";

  let { feature, base, tip, choices }: { feature: string; base: string; tip: string; choices: NativeChoice[] } = $props();
  let selected = $state(0);
  let busy = $state(false);
  let result = $state<Result | null>(null);
  let reason = $state("");
  async function run() {
    const choice = choices[selected];
    if (busy || !choice) return;
    busy = true;
    result = null;
    reason = "";
    try {
      const r = await post<{ observation?: Result; inconclusive?: string }>("/api/native-replay", { feature, base, tip, ...choice });
      result = r.observation ?? null;
      reason = r.inconclusive ?? "";
    } catch (e) {
      reason = e instanceof Error ? e.message : "The project could not be reached.";
    } finally { busy = false; }
  }
</script>

<details>
  <summary>Replay a frozen test</summary>
  <p>Run the same approved Cargo assertion on the base and candidate in separate offline builds.</p>
  <label>Frozen test
    <select bind:value={selected} disabled={busy} onchange={() => { result = null; reason = ""; }}>
      {#each choices as c, i}<option value={i}>{c.requirement} · {c.path}</option>{/each}
    </select>
  </label>
  <button class="btn small" disabled={busy} onclick={run}>{busy ? "Comparing…" : "Compare test results"}</button>
  <div role="status">
    {#if reason}<p>Inconclusive · {reason}</p>{/if}
    {#if result}
      <p><strong>{result.assertion}</strong> · test <code title={result.test_sha256}>{result.test_sha256.slice(7, 17)}</code></p>
      {#each [{ label: "Base", arm: result.base }, { label: "Candidate", arm: result.candidate }] as row}
        <p>{row.label} <code title={row.arm.commit}>{row.arm.commit.slice(0, 10)}</code>
          · {row.arm.outcome === "passed" ? "Passed" : "Assertion failed"} · {row.arm.executed} test ran
          {#if row.arm.position} · line {row.arm.position}{/if}</p>
      {/each}
    {/if}
  </div>
</details>

<style>
  details { margin-bottom: .75rem; padding: .65rem .85rem; border: 1px solid var(--border); border-radius: 6px; background: var(--surface-2); }
  summary { cursor: pointer; font-weight: 600; }
  label { display: grid; gap: .35rem; margin-bottom: .6rem; }
  select { max-width: 100%; font: inherit; }
</style>
