<script lang="ts">
  import ConsumerRecheck from "./ConsumerRecheck.svelte";
  import { onMount } from "svelte";
  import { get, post, q } from "../lib/api";
  import type { FeedbackThread, ThreadSummary } from "../lib/schema.gen";

  let { summary, role, peer, onchanged }: {
    summary: ThreadSummary;
    role: "source" | "target";
    peer: string;
    onchanged: () => void;
  } = $props();

  let thread = $state<FeedbackThread | null>(null);
  let reading = $state(false);
  let sending = $state(false);
  let error = $state("");
  let readFailed = $state(false);
  let draft = $state("");
  let parent = $state<string | null>(null);
  let draftRevision = $state("");
  let attempt: { key: string; id: string } | null = null;
  let input = $state<HTMLTextAreaElement>();
  const who = (author: string) => author === role ? "This project" : peer;
  let revision = $derived(thread?.summary.revision ?? summary.revision);
  let changed = $derived(Boolean(thread && summary.revision !== thread.summary.revision));
  let stale = $derived(!summary.peer_available || summary.problem ? summary : thread?.summary ?? summary);
  let decided = $derived(stale.problem === "closed thread: request has a final decision");
  let oldDraft = $derived(Boolean(draftRevision && draftRevision !== revision));
  let available = $derived(Boolean(!changed && !readFailed && thread?.summary.peer_available && !thread?.summary.problem && summary.peer_available && !summary.problem));
  let parentMessage = $derived(thread?.messages.find((m) => m.id === parent));
  let bytes = $derived(new TextEncoder().encode(draft.trim()).length);

  async function read(cursor?: string | null) {
    if (reading) return;
    reading = true;
    error = "";
    try {
      const result = await get<{ ok: boolean; thread?: FeedbackThread; error?: string }>(
        `/api/feedback/thread${q({ handle: summary.handle, cursor })}`,
      );
      if (!result.thread || !result.ok) throw new Error(result.error ?? "Could not read conversation");
      const next = result.thread;
      if (cursor && thread) {
        const seen = new Set(thread.messages.map((m) => m.id));
        next.messages = [...thread.messages, ...next.messages.filter((m) => !seen.has(m.id))];
        const receipts = new Map((thread.rechecks ?? []).map((r) => [r.input_key, r]));
        for (const r of next.rechecks ?? []) receipts.set(r.input_key, r);
        next.rechecks = [...receipts.values()];
      }
      thread = next;
      readFailed = false;
    } catch (e) {
      readFailed = true;
      error = e instanceof Error ? e.message : "Could not read conversation";
    } finally {
      reading = false;
    }
  }

  function answer(id: string) {
    parent = id;
    draftRevision = revision;
    input?.focus();
  }

  async function send() {
    if (sending || reading || !available || oldDraft || !bytes) return;
    const message = {
      handle: summary.handle, revision: draftRevision || revision, kind: parent ? "answer" : "question",
      parent, text: draft.trim(),
    };
    const key = JSON.stringify(message);
    if (!attempt || attempt.key !== key) attempt = { key, id: crypto.randomUUID() };
    sending = true;
    error = "";
    try {
      const result = await post<{ ok: boolean; error?: string }>("/api/feedback/reply", { ...message, operation_id: attempt.id });
      if (!result.ok) throw new Error(result.error ?? "Could not send message");
      draft = "";
      draftRevision = "";
      parent = null;
      attempt = null;
      await read();
      onchanged();
    } catch (e) {
      error = e instanceof Error ? e.message : "Could not send message";
    } finally {
      sending = false;
    }
  }

  onMount(() => { void read(); });
</script>

<section class="conversation" aria-label="Feedback conversation">
  <header>
    <h4>Conversation</h4>
    <button class="btn small ghost" disabled={reading || sending} onclick={() => { void read(); onchanged(); }}>Refresh</button>
  </header>
  {#if error}<p class="problem" role="alert">{error}</p>{/if}
  {#if stale.problem || !stale.peer_available}
    <p class:problem={!decided} class:quiet={decided}>{decided ? "Conversation closed after the upstream decision." : stale.problem || "Peer unavailable"}{#if !decided && stale.last_observed_at}{` · Last observed ${new Date(stale.last_observed_at * 1000).toLocaleString()}`}{/if}</p>
  {/if}
  {#if changed}<p class="problem">The request changed. Refresh the conversation to read the current revision.</p>{/if}
  {#if thread}
    {#if thread.rechecks?.length || (thread.recheck_attached && thread.status?.state === "fixed" && role === "source")}
      {#key `${thread.summary.revision}:${thread.status?.state === "fixed" ? thread.status.commit : ""}`}
        <ConsumerRecheck handle={summary.handle} candidate={thread.status?.state === "fixed" ? thread.status.commit : null} receipts={thread.rechecks ?? []}
          canCheck={role === "source" && thread.recheck_attached && thread.status?.state === "fixed" && !changed && !readFailed && stale.peer_available && (!stale.problem || decided)}
          onchanged={() => { void read(); onchanged(); }} />
      {/key}
    {/if}
    {#if thread.messages.length}
      <ol aria-label="Messages">
        {#each thread.messages as m (m.id)}
          {@const author = m.author === "source" ? thread.source : thread.target}
          <li>
            <div class="from"><strong title={author}>{who(m.author)}</strong> {m.kind === "question" ? "asked" : "answered"}
              {#if m.revision !== revision}<span> · Earlier request</span>{/if}
            </div>
            {#if m.parent}
              {@const question = thread.messages.find((prior) => prior.id === m.parent)}
              <small>In reply to {question?.text ?? m.parent}</small>
            {/if}
            <p>{m.text}</p>
            {#if m.kind === "question" && m.author !== role && m.revision === revision && available}
              <button class="btn small ghost" disabled={sending} onclick={() => answer(m.id)}>Answer</button>
            {/if}
          </li>
        {/each}
      </ol>
    {:else}
      <p class="quiet">No messages yet.</p>
    {/if}
    {#if thread.next_cursor}<button class="btn small ghost" disabled={reading || sending} onclick={() => void read(thread?.next_cursor)}>Load more {thread.recheck_attached || thread.rechecks?.length ? "entries" : "messages"}</button>{/if}
    {#if oldDraft}
      <p class="problem">The request changed while you were writing. Review its current wording before sending.</p>
      <p>{thread.request.text}</p>
      <button class="btn small" onclick={() => { draftRevision = revision; parent = null; }}>Use current request</button>
    {/if}
    {#if !decided || draft}
    <form onsubmit={(e) => { e.preventDefault(); void send(); }}>
      {#if parent}<small>Answering {parentMessage?.text ?? parent}</small>{/if}
      <label>{parent ? "Your answer" : `Question for ${peer}`}
        <textarea bind:this={input} rows="2" bind:value={draft} disabled={sending || !available} oninput={() => { if (!draftRevision) draftRevision = revision; }}></textarea>
      </label>
      {#if bytes > 4096}<small class="problem">The message limit is 4,096 bytes after redaction.</small>{/if}
      <div class="actions">
        <button class="btn small primary" disabled={!available || reading || sending || oldDraft || !bytes}>{sending ? "Sending…" : parent ? "Send answer" : "Send question"}</button>
        {#if parent}<button type="button" class="btn small ghost" disabled={sending} onclick={() => { parent = null; draftRevision = revision; }}>Cancel answer</button>{/if}
      </div>
    </form>
    {/if}
  {:else if reading}<p class="quiet" role="status">Reading conversation…</p>{/if}
</section>

<style>
  .conversation { margin: 0.6rem 0.25rem 0.8rem; padding: 0.25rem 0 0.15rem 0.85rem; border-inline-start: 2px solid var(--border); font-size: 0.84rem; overflow-wrap: anywhere; }
  header, .actions { display: flex; align-items: center; flex-wrap: wrap; gap: 0.5rem; }
  h4 { margin: 0; font-size: 0.85rem; }
  ol { list-style: none; margin: 0.3rem 0; padding: 0; }
  li { border-top: 1px solid var(--separator); padding: 0.55rem 0; }
  .from, small, .quiet { color: var(--muted); font-size: 0.78rem; }
  strong { color: var(--text); }
  p { margin: 0.25rem 0; white-space: pre-wrap; }
  .problem { color: var(--attention); }
  form, label { display: grid; gap: 0.3rem; }
  form { margin-top: 0.55rem; }
  textarea { box-sizing: border-box; width: min(100%, 42rem); font: inherit; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 6px; padding: 0.4rem; resize: vertical; }
</style>
