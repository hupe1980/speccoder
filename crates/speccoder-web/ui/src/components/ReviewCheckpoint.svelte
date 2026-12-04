<script lang="ts">
  import { onMount } from "svelte";
  import { get, q } from "../lib/api";
  import Diff from "./Diff.svelte";

  // Code keys this view by the project root and feature.
  let { project, feature, base, tip, refresh, refreshing = false }: {
    project: string; feature: string; base: string; tip: string; refresh: () => void; refreshing?: boolean;
  } = $props();

  type Checkpoint = { base: string; tip: string };
  type Delta = { checkpoint: string; tip: string; files: number; patch: string; cut: boolean };
  type Reply = { delta: Delta } | { unavailable: string };
  let saved = $state<Checkpoint | null>(null);
  let reply = $state<Reply | null>(null);
  let restored = $state(false);
  let storageMessage = $state("");
  const key = $derived("speccoder-review-checkpoint:" + JSON.stringify([project, feature]));
  const oid = (s: unknown) => typeof s === "string" && /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/.test(s);

  onMount(() => {
    try {
      const raw = sessionStorage.getItem(key);
      if (raw === null) return;
      const data = JSON.parse(raw);
      if (oid(data?.base) && oid(data?.tip)) saved = { base: data.base, tip: data.tip };
      else storageMessage = "The saved checkpoint is unreadable. Save the current candidate to replace it.";
    } catch { storageMessage = "The tab could not read its saved checkpoint."; }
    finally { restored = true; }
  });

  function remember(value: Checkpoint | null) {
    saved = value;
    storageMessage = "";
    try {
      if (value) sessionStorage.setItem(key, JSON.stringify(value));
      else sessionStorage.removeItem(key);
    } catch {
      storageMessage = value ? "Tab storage is unavailable. This checkpoint lasts until you leave this view." : "Tab storage is unavailable. A previously saved checkpoint may return on reload.";
    }
  }

  $effect(() => {
    const start = saved;
    reply = null;
    if (refreshing || !start || start.base !== base || start.tip === tip) return;
    let active = true;
    const end = tip;
    get<Reply>(`/api/review-delta${q({ feature, base, checkpoint: start.tip, tip: end })}`).then((r) => {
      if (!active) return;
      reply = "delta" in r && (r.delta.checkpoint !== start.tip || r.delta.tip !== end)
        ? { unavailable: "The revisions changed. Refresh Code to compare again." } : r;
    }, () => { if (active) reply = { unavailable: "Could not read the comparison. Refresh Code to try again." }; });
    return () => { active = false; };
  });
</script>

<section aria-label="Review checkpoint" class="checkpoint">
  <h3>Review checkpoint</h3>
  {#if saved}
    <p>Saved <code title={saved.tip}>{saved.tip.slice(0, 10)}</code> → current <code title={tip}>{tip.slice(0, 10)}</code></p>
  {:else}
    <p>Save the candidate you have read. When the agent revises it, see what changed since then.</p>
  {/if}
  <div class="actions">
    {#if !saved || saved.tip !== tip || saved.base !== base}
      <button class="btn small" disabled={!restored || refreshing} onclick={() => remember({ base, tip })}>{saved ? "Move checkpoint here" : "Save current candidate"}</button>
    {/if}
    {#if saved}
      <button class="btn small ghost" disabled={refreshing} onclick={refresh}>Refresh</button>
      <button class="btn small ghost" onclick={() => remember(null)}>Clear checkpoint</button>
    {/if}
  </div>
  <div role="status">
    {#if storageMessage}<p>{storageMessage}</p>{/if}
    {#if saved}
      {#if saved.base !== base}<p>The fork point changed. Read All changes before moving the checkpoint.</p>
      {:else if saved.tip === tip}<p>You are at the saved candidate.</p>
      {:else if !reply || refreshing}<p>Checking committed changes…</p>
      {:else if "unavailable" in reply}<p>{reply.unavailable}</p>
      {:else if !reply.delta.files}<p>The commits have identical file contents and modes.</p>
      {:else}<p>{reply.delta.files} {reply.delta.files === 1 ? "file changed" : "files changed"} since the checkpoint.{reply.delta.cut ? " Only the first 2 MB of the patch are shown." : ""}</p>{/if}
    {/if}
  </div>
  {#if saved?.base === base && saved.tip !== tip && !refreshing && reply && "delta" in reply && reply.delta.files}
    <Diff patch={reply.delta.patch} header={false} {feature} />
  {/if}
</section>

<style>
  .checkpoint h3 { margin-top: 0; }
  .actions { display: flex; flex-wrap: wrap; gap: .5rem; }
</style>
