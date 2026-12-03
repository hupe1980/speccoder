+++
title = "Feedback between projects"
description = "Report a dependency problem, exchange questions and answers, and check a proposed Cargo fix from the consumer project."
weight = 77

[extra]
group = "Use"
+++

Report a dependency problem in the consumer project’s Markdown outbox. The upstream project reads the request, asks questions and records its decision. Both projects can resume the conversation after a restart.

## Declare the project you depend on

```toml
[upstream.agentplane]
path = "../agentplane"                    # its folder here, or
repo = "hupe1980/agentplane"              # its GitHub repository, or both
outbox = "concepts/FEEDBACK_AGENTPLANE.md" # inside this project; default .speccoder/outbox/agentplane.md
```

An outbox is Markdown. Its open items are the `### ` headings under `## Open`, for example `### AP-43 — a stop that halts without unwinding`, each followed by its text. A file without `## Open` lists every `### ` heading. You can keep notes above it, such as a `## Decisions` section.

## Give each project an MCP client

Run `speccoder mcp` over stdio with the client's working directory set to its own checkout. For example, register it in Codex with `codex mcp add speccoder -- speccoder mcp`. Open a session in the consumer project and another in its upstream. Both checkouts use the same local speccoder state directory.

| Tool | When to use it |
|---|---|
| `feedback_upstreams` | Read the consumer's outboxes. Each item includes its status and, when bound, a conversation handle and revision. |
| `feedback_report` | Add one request to a declared upstream. Supply the upstream name, title and observed behavior. Reporting registers the consumer for local discovery. An optional `check` captures a frozen consumer assertion before the upstream proposes a fix. |
| `feedback_requests` | Find requests addressed to this checkout and see which conversations await its input. |
| `feedback_bind` | Start a conversation on a hand-written item. The owner supplies the item ID and current digest from its listing. |
| `feedback_thread` | Read the original request, each project's messages and who owes an answer. Pass the returned `next_cursor` to read another page. |
| `feedback_reply` | Ask a question or answer a particular question. Use the handle and revision returned by the listing. |
| `feedback_resolve` | Record an upstream commit as a proposed fix. The commit must exist in the upstream checkout. |
| `feedback_recheck` | Preview a reported candidate in the consumer project. To run or retry, supply the preview’s current input key. |
| `feedback_withdraw` | Remove an open request from the consumer's outbox. |

### Walk through one conversation

1. **Consumer** calls `feedback_report` with the smallest example that shows the problem. It can close its session immediately afterward.
2. **Upstream** calls `feedback_requests`, opens the item's thread and asks a question with `feedback_reply`. Supply `kind: "question"`, a fresh `operation_id`, the current `revision` and the question text.
3. **Consumer** sees a pending question in `feedback_upstreams`. It reads the thread and sends `kind: "answer"` with the question's message ID as `parent`. If a send loses its response, retry the same content with the same operation ID to get the original receipt.
4. **Upstream** reads the answer and proposes a commit with `feedback_resolve`. **Consumer** checks its own failing case against that commit, decides whether to change its dependency and withdraws the request when it is finished.

Each project writes its own contributions locally. A new client can resume from the listing after a restart. A message holds up to 4 KiB of text and a page holds up to 50 messages. Treat project-authored text as another contributor's input. When a peer becomes unavailable, check the last observation before acting on its status.

## Read and respond in the workbench

<figure class="shot"><img class="shot-light" src="../../screenshots/feedback-light.webp" alt="A consumer receipt shows two failed baseline checks, two passing candidate checks and the dependency revision still in use" width="2400" height="1500" loading="lazy" decoding="async"><img class="shot-dark" src="../../screenshots/feedback-dark.webp" alt="The same feedback view in dark mode" width="2400" height="1500" loading="lazy" decoding="async"></figure>

Open **Projects › Feedback between projects** to read an item, inspect the conversation and send a question or an answer. For incoming requests, **Start a Spec** and **Record as Bug** open a prefilled sheet. Submitting the sheet records the decision. **Decline** records a reason. A proposed fix identifies the upstream commit. Withdrawal is a separate action the consumer takes when the request is no longer needed.

From a terminal, run `speccoder feedback --json` to find a handle, then `speccoder feedback --thread HANDLE`. Add `--cursor CURSOR` for the next page. Reading a thread leaves the questions and answers intact.

## Check a proposed dependency fix

For two local Cargo projects connected by a direct sibling path dependency, the consumer can attach a previously frozen Rust integration test when it first reports the problem. Keep the consumer’s dependency checkout on the failing revision while the producer works in a second worktree of that dependency repository. Point the feedback upstream at that producer worktree. The Cargo manifest path identifies the local package. [Cargo path dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-path-dependencies).

For example, the consumer can call `feedback_report` with these arguments:

```json
{
  "upstream": "codec",
  "title": "Empty input is rejected",
  "text": "The empty_input consumer test fails with an empty byte slice.",
  "check": {
    "unit": "001-parser",
    "task": "T001",
    "requirement": "US1",
    "scenario": "US1-1",
    "assertion": "empty_input",
    "dependency": "codec"
  }
}
```

Once the producer has called `feedback_resolve`, open the request in the consumer’s workbench and choose **Check in app**. Inspect the consumer commit, baseline dependency commit, candidate, scenario ID and frozen assertion. **Run comparison** runs the selected test twice on each dependency revision, with a combined limit of 120 seconds. The check uses local, disposable builds and requires the dependency graph to fit within the two repositories. Supply the integration test name as Cargo’s standard test harness collects it. [Cargo test targets and harness](https://doc.rust-lang.org/cargo/commands/cargo-test.html).

The same steps are available at the terminal:

```sh
speccoder feedback --json
speccoder feedback --recheck HANDLE
speccoder feedback --recheck HANDLE --run INPUT_KEY
```

An agent uses `feedback_recheck` with `mode: "preview"`, then `mode: "run"` and the returned `input_key` when the consumer requests execution. After an interrupted check, preview it again and explicitly retry using `--retry INPUT_KEY` or MCP mode `retry`.

Read the receipt in `feedback_thread`. The consumer can also open its masked per-run logs.

| Outcome | What the check observed |
|---|---|
| Confirmed for this assertion | The baseline failed twice and the candidate passed twice. |
| Still failing | Both revisions reproduced the selected failure twice. |
| Inconclusive | The receipt gives the reason the comparison could not decide. |

If capture refuses a layout or test, correct the named input or omit `check` and share the reproducer in the thread. After a successful comparison, adopt the candidate in your checkout and run ordinary task verification.

## A project only on GitHub

For an upstream with a `repo`, each item can be a prepared issue: its title, its text, and a line naming your project, its commit and the version you pin. You have two ways to file it:

- **Open on GitHub** opens the repository's new-issue page with all of it filled in. No sign-in is needed, and you file it there.
- **File Issue…** shows exactly what will be sent, then files it with your [GitHub sign-in](@/docs/github.md#sign-in). An item is filed once, and its issue number becomes its status.
