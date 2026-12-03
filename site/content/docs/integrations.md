+++
title = "Integrations"
description = "Use speccoder from Zed and JetBrains over the Agent Client Protocol, give it MCP tools, let Copilot, OpenCode, Claude Code, Codex or Gemini CLI make the attempts, run it in CI, and as a Spec Kit workflow step."
weight = 81

[extra]
group = "Use"
+++

## Planning format coverage

Use these fixtures to match your project's release and installation profile to an operation that speccoder actually exercises. The 1.4.7 and 2.3.0 entries link to the upstream source or package used for capture. Earlier releases link to repository fixtures. The Kiro and cc-sdd examples exercise authored layouts.

<!-- reviewed-format-coverage -->

| Format | Release or example layout | Profile | Checked behavior |
|---|---|---|---|
| Spec Kit | [0.13.4](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-speckit/tests/fixtures/compat/0.13.4), [0.15.2](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-speckit/tests/fixtures/compat/0.15.2), [0.16.5](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-speckit/tests/fixtures/compat/0.16.5), [1.0.13](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-speckit/tests/fixtures/compat/1.0.13), [1.1.3](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-speckit/tests/fixtures/compat/1.1.3), [1.2.3](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-speckit/tests/fixtures/compat/1.2.3) | Claude | Feature and task-template parsing, Planning skill discovery and policy |
| Spec Kit | [1.1.3](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-speckit/tests/fixtures/compat/1.1.3-bug-ext) | Claude + bug extension | Bug assessment and task handoff |
| Spec Kit | [1.4.7](https://github.com/github/spec-kit/tree/d368e78c2a790f0312b09ec599edde34404a1b1d) | Codex | Recorded feature, four task states and installed planning skill |
| Spec Kit | [1.4.7](https://github.com/github/spec-kit/tree/d368e78c2a790f0312b09ec599edde34404a1b1d) | Claude | Recorded feature, four task states and installed planning skill |
| OpenSpec | [1.14.3](https://github.com/hupe1980/speccoder/tree/54c4118cb69adcf1d317adefd00e9fcd9af7bf2a/crates/speccoder-openspec/tests/fixtures/1.14.3) | Claude + agents | Validation and task agreement |
| OpenSpec | [2.3.0](https://registry.npmjs.org/@fission-ai%2fopenspec/2.3.0) | Claude + agents | Validation and task agreement, Change listing, Router guidance and direct planning skill |
| Kiro / cc-sdd | [issue-triage](https://github.com/hupe1980/speccoder/tree/main/crates/speccoder-kiro/tests/fixtures/issue-triage) | Synthetic layout | EARS criteria, optional tasks and existing ticks |
| Kiro / cc-sdd | [photo-albums](https://github.com/hupe1980/speccoder/tree/main/crates/speccoder-kiro/tests/fixtures/photo-albums) | Synthetic layout | Parallel subtasks and explicit dependencies |
| Kiro / cc-sdd | [bugfix](https://github.com/hupe1980/speccoder/tree/main/crates/speccoder-kiro/tests/fixtures/bugfix) | Synthetic layout | Current, expected and unchanged statements |

<!-- end-reviewed-format-coverage -->

The weekly probes and manual runs report candidates separately. A failed download, a changed source identity or a parser disagreement leaves the reviewed table intact. See the [planning guide](@/docs/planning.md), [OpenSpec](@/docs/openspec.md) and [Kiro](@/docs/kiro.md) for the corresponding workflows.

From a source checkout with Cargo dependencies cached, run `just compat` for the offline suite or replay one of the reviewed captures:

```sh
python3 scripts/compat/probe.py replay speckit crates/speccoder-speckit/tests/fixtures/compat/1.4.7-codex
python3 scripts/compat/probe.py replay speckit crates/speccoder-speckit/tests/fixtures/compat/1.4.7-claude
python3 scripts/compat/probe.py replay openspec crates/speccoder-openspec/tests/fixtures/2.3.0
```

To investigate a newer release, run `scripts/speckit-fixture.sh VERSION --profile codex --dest NEW_DIRECTORY` or `scripts/openspec-fixture.sh VERSION --dest NEW_DIRECTORY`. The adjacent report identifies the source, checks and repeat command. Review the candidate before updating the index.

## Editors (ACP)

`speccoder acp` speaks the [Agent Client Protocol](https://agentclientprotocol.com) on stdio, so editors with ACP agents — Zed, JetBrains IDEs and others — can drive speccoder. In Zed:

```json
{
  "agent_servers": {
    "speccoder": { "command": "speccoder", "args": ["acp"] }
  }
}
```

| Slash command | Does |
|---|---|
| `/run`, `/run T005`, `/run --converge`, `/run --parallel 2` | Run the ready tasks, or one |
| `/converge` | Assess the finished feature against its spec and append what remains |
| `/inbox` | What waits for your decision, in every feature |
| `/report`, `/status`, `/cost` | The evidence, the current or last run, tokens and money |
| Spec Kit: `/specify <what to build>`, `/clarify`, `/plan`, `/tasks`, `/analyze`; OpenSpec: `/propose <what to change>` | The planning skills of the project's format; a Kiro project offers none (its specs are written in Kiro) |
| any words without `/`, or `/ask <question>` | [Ask](@/docs/web.md#ask) about the project, in the session's conversation |

- Tasks and the model's tool calls appear as the editor's tool calls; during `/run` the feature's tasks are the editor's plan.
- A call that needs a person becomes the editor's permission dialog, with the [inline prompt](@/docs/approvals.md#inline)'s content and choices. Rejecting asks for a reason in a form when the editor can show one; dismissing the dialog stops the task.
- A question streams its answer; what it read shows as tool calls and each source it cites as a link to the file. A change it suggests is a permission dialog showing the command it would record: only **Record** records it; **Not now** leaves everything as it was.
- Cancelling stops a feature run before its next task, and an Ask answer at once.
- The model and key come from `speccoder.toml` and the environment, as on the command line.

## MCP servers

Give the model tools from any stdio [Model Context Protocol](https://modelcontextprotocol.io) server:

```toml
[mcp.notes]
command = ["notes-server", "--stdio"]
allow = ["list_notes"]        # called without approval
deny = ["delete_everything"]  # never offered
```

- Servers start in the worktree for each task, inside the sandbox, with a scrubbed environment; their tools appear to the model as `mcp__<server>__<tool>`.
- Every call of a tool not in `allow` needs approval; whatever a tool writes is still caught by the diff audit and the verifier.
- **Allowed tools stay what you reviewed.** The first time speccoder sees an allowed tool it records a digest of its name, description, schema and annotations. If the server changes any of that, the run warns and each call of the tool needs approval until a person approves one.

## External agents

Let another coding agent make the attempts while speccoder decides its calls and judges the result:

```toml
[executor]
agent = "copilot"    # or "opencode", "claude", "codex", "gemini"
```

| `agent` | Starts (over the [Agent Client Protocol](https://agentclientprotocol.com)) |
|---|---|
| `copilot` | GitHub Copilot: `copilot --acp`, else `npx -y @github/copilot@1.0.105 --acp` |
| `opencode` | OpenCode: `opencode acp` |
| `claude` | Claude Code: `npx -y @agentclientprotocol/claude-agent-acp@0.98.0` |
| `codex` | Codex: `npx -y @agentclientprotocol/codex-acp@2.3.0` |
| `gemini` | Gemini CLI: `npx -y @google/gemini-cli@0.66.0 --acp` |

- Any other ACP agent: `kind = "acp"` with `argv = ["my-agent", "--acp"]`. A program that is not an ACP agent: `kind = "command"` with `argv` — the task on stdin, its summary on stdout, judged from the diff alone.
- `model` selects the agent's model where it offers a choice; `mode` keeps a permission mode of your choosing; `timeout_secs` (default `1800`) bounds one attempt — then speccoder cancels the turn and stops the agent.
- `speccoder run --agent opencode` (and the app's Run ▾ menu) picks the agent for one run; `speccoder.toml` is unchanged. `speccoder doctor --agents` and Settings › Executor show each agent as *installed*, *signed in* and *asks first*, with the one step that fixes a missing tick. speccoder never signs an agent in: a sign-in it needs stops the task with [`EXECUTOR-LOGIN`](@/docs/codes.md#executor-login) and the agent's own login command.

**What speccoder governs.**

- Before the first prompt it puts the agent into its ask-first mode, unless you set `mode`. OpenCode starts with every permission rule set to ask (merged into your `OPENCODE_CONFIG_CONTENT`).
- A request naming a credential, a protected file or a place outside the worktree is refused; so is a fetch.
- **Everything else the agent does itself asks you**: reads, edits, searches and commands (they run outside the sandbox). *For this task* allows exactly that request again.
- On the first read you can allow **plain reads for this task**: one regular file in the worktree, by `read` or a lone `cat`/`head`/`tail`/`wc`. Not a link, nothing under `.git/` or git-ignored, no credential and nothing that would be masked.
- speccoder answers *allow once*, never *always*. A call that needs you waits at the terminal, in Needs You or for `task approve`; that time does not count against `timeout_secs`.
- Files and commands the agent runs through speccoder's file and terminal access get the protected paths, masking, the command policy and the OS sandbox.

**What stays outside.**

- The agent is its own process with your environment. What it does without asking never reaches speccoder: some agents read files unasked, and an allow rule in its own settings (Claude Code's `permissions.allow`, also in a repository's `.claude/settings.json`; Gemini's `tools.allowed`; Copilot's allowed tools) skips asking.
- speccoder checks afterwards: an edit or command reported done without an allowed request marks the run *decides alone*. A switch to a mode that decides alone, or one no recording knows, cancels the turn; an agent version no recording knows says *not known whether it asks*.
- Decisions rest on what the agent declares: what it runs may differ from what it asked, and a call it never reports is not seen.

The worktree, the acceptance tests, the diff audit, the checks, the verdict, retries and committing are the same as for every attempt. A final message starting with `BLOCKED:`, or a turn that changed nothing, is an honest stop. See [security](@/docs/security.md#external-agents).

## CI and scripting

`--json` (one result object), `--events` (JSON Lines ending in that object) and the exit codes are stable contracts with published schemas; see the [CLI reference](@/docs/cli.md#json-output). Exit 23 always means "a person is needed". For unattended runs use `--no-prompt`: a call that needs approval waits for [`task approve`](@/docs/approvals.md#later) instead of prompting.

### GitHub Actions

Under `GITHUB_ACTIONS=true`, `run` and `report` append the feature's report as Markdown to the job summary and annotate tasks: a warning for `regression only` and suspected gaming, an error for failed and blocked tasks. They stay within GitHub's limits: ten annotations of a kind per step (a notice counts the rest), a summary under 1 MiB (the least important sections left out, and said so). The model's own words appear in neither.

```yaml
- run: speccoder run --no-prompt
  env:
    ANTHROPIC_API_KEY: …   # from the repository's secrets
```

`speccoder report --markdown` prints the same Markdown anywhere. Pull requests: [GitHub](@/docs/github.md#its-pull-request); checking evidence on them: [the evidence check](@/docs/github.md#evidence-check). Spec Kit workflow steps: [planning](@/docs/planning.md#spec-kit-workflows).
