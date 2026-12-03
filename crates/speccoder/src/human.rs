//! Human-readable reports (contracts/inspect.md).

use std::io::{self, Write};
use std::path::Path;

use speccoder_core::verify::{CheckStatus, VerifyReport};
use speccoder_core::{
    ApprovalsReport, ConvergeReport, CostReport, EvalReport, ProposeReport, RunReport,
    StatusReport, WorktreeReport,
};

use speccoder_core::snapshot::{
    Artifacts, ConstitutionState, DependencyMode, Diagnostic, ProjectSnapshot, ScheduledTask,
    SelectionReason, Severity, Task, TaskState,
};

/// The full `inspect` report.
pub fn inspect(w: &mut impl Write, s: &ProjectSnapshot) -> io::Result<()> {
    let name = Path::new(&s.root)
        .file_name()
        .map_or_else(|| s.root.clone(), |n| n.to_string_lossy().into_owned());
    let mut kit = vec![s.speckit.integration.clone(), s.speckit.script.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
    if !kit.is_empty() {
        kit = format!(" ({kit})");
    }
    let version = s.speckit.version.as_deref().unwrap_or("version unknown");
    let kiro = s.format == speccoder_core::spec::FormatKind::Kiro;
    match &s.openspec {
        Some(o) => writeln!(w, "Project    {name:<24} OpenSpec (schema {})", o.schema)?,
        None if kiro => writeln!(w, "Project    {name:<24} Kiro")?,
        None => writeln!(w, "Project    {name:<24} Spec Kit {version}{kit}")?,
    }
    writeln!(w, "Root       {}", s.root)?;
    let unit = if s.openspec.is_some() {
        "Change "
    } else if kiro {
        "Spec   "
    } else {
        "Feature"
    };

    match &s.feature {
        Some(f) => {
            let why = match (s.selection.reason, s.openspec.is_some()) {
                (SelectionReason::Argument, false) => "from --feature",
                (SelectionReason::Argument, true) => "from --change",
                (SelectionReason::Environment, _) => "from SPECIFY_FEATURE_DIRECTORY",
                (SelectionReason::Recorded, _) => "recorded in .specify/feature.json",
                (SelectionReason::OnlyFeature, false) if kiro => "the only spec",
                (SelectionReason::OnlyFeature, false) => "the only feature",
                (SelectionReason::OnlyFeature, true) => "the only active change",
                (SelectionReason::None, _) => "",
            };
            writeln!(w, "{unit}    {:<24} ({why})", f.feature.name)?;
            match &s.openspec {
                Some(o) => {
                    let mark = |b: bool| if b { "✓" } else { "–" };
                    writeln!(
                        w,
                        "Artifacts  context {}  proposal {}  design {}  deltas {}  tasks {}",
                        mark(o.context.is_some()),
                        mark(f.artifacts.research),
                        mark(f.artifacts.plan),
                        mark(f.artifacts.spec),
                        mark(f.artifacts.tasks),
                    )?;
                    if !o.requirements.is_empty() {
                        writeln!(w, "Requirements")?;
                        for r in &o.requirements {
                            let n = r.scenarios.len();
                            let scenarios = match (r.operation.as_str(), n) {
                                ("renamed" | "removed", _) => String::new(),
                                (_, 1) => " (1 scenario)".to_owned(),
                                (_, n) => format!(" ({n} scenarios)"),
                            };
                            writeln!(
                                w,
                                "  {:<9}{}: {}{scenarios}",
                                r.operation, r.capability, r.name
                            )?;
                        }
                    }
                }
                None if kiro => {
                    let mark = |b: bool| if b { "✓" } else { "–" };
                    let bugfix = s
                        .diagnostics
                        .iter()
                        .any(|d| d.code.starts_with("kiro.bugfix"));
                    writeln!(
                        w,
                        "Artifacts  steering {}  {} {}  design {}  tasks {}",
                        mark(
                            s.constitution == speccoder_core::snapshot::ConstitutionState::Present
                        ),
                        if bugfix { "bugfix" } else { "requirements" },
                        mark(f.artifacts.spec),
                        mark(f.artifacts.plan),
                        mark(f.artifacts.tasks),
                    )?;
                }
                None => writeln!(w, "Artifacts  {}", artifacts(s.constitution, &f.artifacts))?,
            }
            let bugfix = kiro && s.diagnostics.iter().any(|d| d.code == "kiro.bugfix");
            match (&f.tasks, &f.schedule) {
                // A bug's task list is closed by its verified fix, all at once.
                (Some(t), _) if bugfix => {
                    writeln!(
                        w,
                        "Tasks      {} total · {} done · ticked together when the fix is verified",
                        t.totals.total, t.totals.done
                    )?;
                    for task in &t.tasks {
                        let mark = if task.done { "x" } else { " " };
                        writeln!(w, "  [{mark}] {:<14} {}", task.id, task.title)?;
                    }
                }
                (Some(t), Some(sched)) => {
                    writeln!(
                        w,
                        "Tasks      {} total · {} done · {} ready · {} blocked",
                        t.totals.total, sched.totals.done, sched.totals.ready, sched.totals.blocked
                    )?;
                    if t.dependency_mode == DependencyMode::Declared {
                        writeln!(
                            w,
                            "           dependencies as declared per task (Format line)"
                        )?;
                    }
                    if t.dependency_mode == DependencyMode::Chain && kiro {
                        writeln!(
                            w,
                            "           in number order; a parent closes with its last sub-task"
                        )?;
                        for run in speccoder_core::graph::side_by_side(t) {
                            let (first, last) = (&run[0], &run[run.len() - 1]);
                            let ids = if run.len() == 2 {
                                format!("{first} and {last}")
                            } else {
                                format!("{first}–{last}")
                            };
                            writeln!(w, "           {ids} run side by side (P)")?;
                        }
                    } else if t.dependency_mode == DependencyMode::Chain {
                        writeln!(w, "           a chain: groups in order, tasks in order")?;
                    }
                    for (task, st) in t.tasks.iter().zip(&sched.tasks) {
                        writeln!(w, "  {}", task_line(task, st))?;
                    }
                }
                (Some(t), None) => {
                    writeln!(
                        w,
                        "Tasks      {} total · {} done · {} open",
                        t.totals.total, t.totals.done, t.totals.open
                    )?;
                }
                (None, _) => writeln!(w, "Tasks      none (no tasks.md)")?,
            }
        }
        None => writeln!(w, "{unit}    none")?,
    }

    if !s.diagnostics.is_empty() {
        writeln!(w, "Diagnostics")?;
        for d in &s.diagnostics {
            writeln!(w, "  {}", diagnostic(d))?;
        }
    }
    writeln!(w, "No files modified.")
}

/// Why no feature could be selected, with the available features.
pub fn selection_needed(w: &mut impl Write, s: &ProjectSnapshot) -> io::Result<()> {
    for d in s
        .diagnostics
        .iter()
        .filter(|d| d.code.starts_with("select."))
    {
        writeln!(w, "speccoder inspect: {}", d.message)?;
    }
    let (units, how) = if s.openspec.is_some() {
        ("Changes:", "Select one with --change <id>.")
    } else {
        ("Features:", "Select one with --feature <name or number>.")
    };
    writeln!(w, "{units}")?;
    for f in &s.features {
        writeln!(w, "  {}", f.name)?;
    }
    writeln!(w, "{how}")
}

fn artifacts(constitution: ConstitutionState, a: &Artifacts) -> String {
    let mark = |b: bool| if b { "✓" } else { "–" };
    let c = match constitution {
        ConstitutionState::Present => "✓",
        ConstitutionState::Unfilled => "template",
        ConstitutionState::Absent => "–",
    };
    format!(
        "constitution {c}  spec {}  plan {}  tasks {}  research {}  data-model {}  contracts {}  quickstart {}  checklists {}",
        mark(a.spec),
        mark(a.plan),
        mark(a.tasks),
        mark(a.research),
        mark(a.data_model),
        mark(a.contracts),
        mark(a.quickstart),
        mark(a.checklists),
    )
}

fn task_line(t: &Task, st: &ScheduledTask) -> String {
    let check = if t.done { "[x]" } else { "[ ]" };
    let p = if t.parallel { "[P]" } else { "" };
    let story = t.story.as_deref().unwrap_or("");
    let look = crate::style::out();
    let state = match st.state {
        TaskState::Done => String::new(),
        TaskState::Ready => "ready".to_owned(),
        TaskState::Blocked => blocked_by(&st.blocked_by),
    };
    if look.screen_reader {
        let state = if state.is_empty() {
            "done"
        } else {
            state.as_str()
        };
        return format!("task: {} {} — {state}", t.id, t.title);
    }
    // The title takes what the line leaves beside the fixed columns and a
    // state column of the same width on every row (so states line up), at
    // most TITLE_WIDTH.
    let width = look
        .width
        .saturating_sub(4 + 6 + 4 + 5 + 2 + 32)
        .clamp(16, TITLE_WIDTH);
    let line = format!(
        "{check} {:<5} {p:<3} {story:<4} {}",
        t.id,
        pad(&shorten(&t.title, width), width),
    );
    let token = match st.state {
        TaskState::Done => crate::style::Token::Verified,
        TaskState::Ready => crate::style::Token::Ready,
        TaskState::Blocked => crate::style::Token::Blocked,
    };
    format!("{line}  {}", look.paint(token, &state))
        .trim_end()
        .to_owned()
}

/// `blocked by T003, T004, T005 (+2)`
fn blocked_by(ids: &[String]) -> String {
    const SHOWN: usize = 3;
    let mut s = format!(
        "blocked by {}",
        ids.iter()
            .take(SHOWN)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    );
    if ids.len() > SHOWN {
        s.push_str(&format!(" (+{})", ids.len() - SHOWN));
    }
    s
}

/// Task titles are cut to one terminal line; `--json` carries them in full.
const TITLE_WIDTH: usize = 72;

/// `s` cut to `max` display columns (never mid-character), with `…`.
fn shorten(s: &str, max: usize) -> String {
    crate::style::out().fit(s, max)
}

/// `s` padded with spaces to `cols` display columns.
fn pad(s: &str, cols: usize) -> String {
    let w = crate::style::width(s);
    format!("{s}{}", " ".repeat(cols.saturating_sub(w)))
}

fn diagnostic(d: &Diagnostic) -> String {
    let sev = match d.severity {
        Severity::Error => "error  ",
        Severity::Warning => "warning",
        Severity::Info => "info   ",
    };
    let loc = match (&d.path, d.line) {
        (Some(p), Some(l)) => format!("{p}:{l}  "),
        (Some(p), None) => format!("{p}  "),
        _ => String::new(),
    };
    let hint = d
        .hint
        .as_deref()
        .map(|h| format!(" — {h}"))
        .unwrap_or_default();
    format!("{sev}  {}  {loc}{}{hint}", d.code, d.message)
}

/// Failing tests listed per check before eliding the rest.
const FAILING_SHOWN: usize = 10;
/// Sandbox denials shown per failed check (the report keeps up to ten).
const DENIALS_SHOWN: usize = 5;

/// What the sandbox denied a failed check, as report lines: at most
/// [`DENIALS_SHOWN`], the count of the rest, and what the record cannot
/// show. Nothing without a denial: a note alone would only repeat itself
/// under every failed check.
fn sandbox_lines(d: &speccoder_core::verify::Denials) -> Vec<String> {
    if d.denied.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<String> = d
        .denied
        .iter()
        .take(DENIALS_SHOWN)
        .map(|l| format!("sandbox denied: {l}"))
        .collect();
    let rest = d.denied.len().saturating_sub(DENIALS_SHOWN) + d.more;
    if rest > 0 {
        lines.push(format!("… and {rest} more"));
    }
    if let Some(note) = &d.note {
        lines.push(format!("({note})"));
    }
    lines
}

/// The `verify` report.
pub fn verify(w: &mut impl Write, r: &VerifyReport) -> io::Result<()> {
    writeln!(w, "Root       {}", r.root)?;
    writeln!(w, "Checks     tier {}", r.tier)?;
    for c in &r.checks {
        let mark = match c.status {
            CheckStatus::Passed => "✓",
            CheckStatus::Skipped => "–",
            _ => "✗",
        };
        let status = format!("{:?}", c.status).to_lowercase();
        let tests = c
            .test_counts()
            .map(|(p, f, s)| format!("  {p} passed · {f} failed · {s} skipped"))
            .unwrap_or_default();
        let secs = c.duration_ms as f64 / 1000.0;
        writeln!(
            w,
            "  {mark} {:<12} {status:<10} {secs:>7.1}s{tests}",
            c.name
        )?;
        if let Some(note) = &c.note {
            writeln!(w, "      {note}")?;
        }
        let failing: Vec<_> = c
            .tests
            .iter()
            .flatten()
            .filter(|t| t.outcome.is_failing())
            .collect();
        for t in failing.iter().take(FAILING_SHOWN) {
            writeln!(w, "      failed: {}", t.id)?;
        }
        if failing.len() > FAILING_SHOWN {
            writeln!(w, "      … and {} more", failing.len() - FAILING_SHOWN)?;
        }
        if c.status.is_failure() && c.tests.is_none() {
            let tail = if c.stderr_tail.trim().is_empty() {
                &c.stdout_tail
            } else {
                &c.stderr_tail
            };
            for line in tail
                .lines()
                .rev()
                .take(5)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
            {
                writeln!(w, "      | {line}")?;
            }
        }
        for line in sandbox_lines(&c.sandbox) {
            writeln!(w, "      {line}")?;
        }
    }
    if let Some(cmp) = &r.comparison {
        writeln!(
            w,
            "Baseline   {} → {} tests · {} regressions · {} failing before and now · {} new",
            cmp.count_before,
            cmp.count_after,
            cmp.regressions.len(),
            cmp.pre_existing.len(),
            cmp.new_tests.len()
        )?;
        for reg in &cmp.regressions {
            writeln!(w, "      regression: {} is {}", reg.id, reg.now)?;
        }
    }
    writeln!(
        w,
        "{}",
        if r.passed {
            "Verification passed."
        } else {
            "Verification failed."
        }
    )
}

/// Where speccoder works.
pub fn worktree(w: &mut impl Write, r: &WorktreeReport) -> io::Result<()> {
    let opt = |s: &Option<String>| s.clone().unwrap_or_default();
    writeln!(w, "Feature    {}", r.feature)?;
    writeln!(
        w,
        "Worktree   {}  ({})",
        opt(&r.path),
        if r.created { "created" } else { "reused" }
    )?;
    writeln!(w, "Branch     {}", opt(&r.branch))?;
    writeln!(w, "Base       {}", opt(&r.base))?;
    writeln!(w, "Your checkout was not modified.")
}

/// Why speccoder will not use a worktree here.
pub fn worktree_refused(w: &mut impl Write, r: &WorktreeReport) -> io::Result<()> {
    for p in &r.refused_paths {
        writeln!(w, "  {:<10} {}", p.reason, p.path)?;
    }
    Ok(())
}

/// A proposal: printed, recorded, never executed.
pub fn propose(w: &mut impl Write, p: &ProposeReport) -> io::Result<()> {
    let empty = serde_json::Value::Null;
    let prop = p.proposal.as_ref().unwrap_or(&empty);
    writeln!(w, "Task       {} ({})", p.task, p.feature)?;
    writeln!(
        w,
        "Summary    {}",
        prop["summary"].as_str().unwrap_or_default()
    )?;
    for (key, label) in [
        ("steps", "Steps"),
        ("files", "Files"),
        ("checks", "Checks"),
        ("risks", "Risks"),
    ] {
        let items = prop[key].as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            continue;
        }
        writeln!(w, "{label}")?;
        for (i, item) in items.iter().enumerate() {
            let text = item.as_str().unwrap_or_default();
            if key == "steps" {
                writeln!(w, "  {}. {text}", i + 1)?;
            } else {
                writeln!(w, "  - {text}")?;
            }
        }
    }
    if let Some(u) = &p.usage {
        let n = |k: &str| u[k].as_u64().unwrap_or(0);
        writeln!(
            w,
            "Usage      {} in · {} out · {} cache read · {} cache write",
            n("input_tokens"),
            n("output_tokens"),
            n("cache_read_tokens"),
            n("cache_write_tokens")
        )?;
    }
    writeln!(
        w,
        "Run        {}  (speccoder replay {} reproduces it without the model)",
        p.run_id, p.run_id
    )?;
    writeln!(w, "Nothing was executed.")
}

/// One attempt and its verdict. The model's report is shown as its claim.
pub fn run(w: &mut impl Write, r: &RunReport, message: &str) -> io::Result<()> {
    writeln!(w, "Task       {} ({})", r.task, r.feature)?;
    writeln!(w, "Worktree   {}", r.worktree)?;
    writeln!(w, "Attempt    {}", r.attempt_status)?;
    for c in &r.tool_calls {
        let tool = c["tool"].as_str().unwrap_or_default();
        let decision = c["decision"].as_str().unwrap_or_default();
        let what = c["arguments"]["path"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| {
                c["arguments"]["argv"].as_array().map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
            })
            .unwrap_or_default();
        let mut failed = if c["ok"].as_bool() == Some(false) {
            " (failed)".to_owned()
        } else {
            String::new()
        };
        // Who decided, when a person did.
        if let Some(name) = c["approver"]["name"].as_str() {
            let verb = if c["rejected_by"] == "person" {
                "rejected"
            } else {
                "approved"
            };
            failed.push_str(&format!(
                " — {verb} by {name} ({})",
                c["approver"]["via"].as_str().unwrap_or("?")
            ));
        }
        // Nobody asked: the sandbox confined it.
        if c["contained"] == true {
            failed.push_str(" — contained");
        }
        writeln!(
            w,
            "  {decision:<8} {tool:<12} {}{failed}",
            shorten(&what, 60)
        )?;
    }
    if let Some(reason) = &r.reason {
        writeln!(w, "Reason     {reason}")?;
    }
    if !r.instructions.is_empty() {
        let files: Vec<String> = r
            .instructions
            .iter()
            .map(|i| {
                if i.cut {
                    format!("{} (cut)", i.path)
                } else {
                    i.path.clone()
                }
            })
            .collect();
        writeln!(w, "Guided by  {}", files.join(", "))?;
    }
    if let Some(a) = &r.attestation {
        let detail = match (
            a["state"].as_str(),
            a["signer"].as_str(),
            a["reason"].as_str(),
        ) {
            (Some("signed"), Some(signer), _) => format!("signed ({signer})"),
            (Some(state), _, Some(why)) => format!("{state} — {why}"),
            (Some(state), ..) => state.to_owned(),
            _ => String::new(),
        };
        writeln!(w, "Attested   {detail}")?;
    }
    if let Some(p) = &r.pending {
        writeln!(
            w,
            "Pending    {} {} — {}",
            p["tool"].as_str().unwrap_or_default(),
            p["arguments"],
            p["reason"].as_str().unwrap_or_default()
        )?;
    }
    if let Some(m) = &r.model_report {
        writeln!(
            w,
            "Model says {} ({})",
            m["summary"].as_str().unwrap_or_default(),
            m["status"].as_str().unwrap_or_default()
        )?;
    }
    if r.changes.is_empty() {
        writeln!(w, "Changes    none")?;
    } else {
        writeln!(w, "Changes")?;
        for (path, kind) in &r.changes {
            writeln!(w, "  {kind:<9} {path}")?;
        }
    }
    if let Some(a) = &r.acceptance {
        if let Some(why) = a["skipped"].as_str() {
            writeln!(w, "Acceptance skipped: {why}")?;
        } else {
            let mark = |v: &serde_json::Value| match v.as_bool() {
                Some(true) => "✓",
                Some(false) => "✗",
                None => "–",
            };
            let files: Vec<&str> = a["files"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|f| f.as_str())
                .collect();
            let class = a["red_class"].as_str().unwrap_or_default();
            let kind = match class {
                "absent" => " (absent: what the task adds did not exist)",
                _ => "",
            };
            writeln!(
                w,
                "Acceptance {}  red {}{kind} green {}  (spec-derived, frozen)",
                files.join(", "),
                mark(&a["red"]),
                mark(&a["green"])
            )?;
            if a["red"] == false && !class.is_empty() && class != "passed" {
                let first = a["excerpt"]
                    .as_str()
                    .and_then(|e| e.lines().next())
                    .unwrap_or_default();
                writeln!(
                    w,
                    "  acceptance: not demonstrated ({}){}",
                    class.replace('_', " "),
                    if first.is_empty() {
                        String::new()
                    } else {
                        format!(" — {first}")
                    }
                )?;
            }
        }
        if let Some(line) = held_out_line(&a["held_out"]) {
            writeln!(w, "Held-out   {line}")?;
        }
    }
    if let Some(st) = &r.strength {
        for line in strength_lines(st) {
            writeln!(w, "{line}")?;
        }
    }
    for g in &r.gates {
        let why = g
            .reason
            .as_deref()
            .map(|r| format!(" — {r}"))
            .unwrap_or_default();
        writeln!(
            w,
            "Gate       {} {} ({}){why}",
            gate_mark(g.outcome),
            g.name,
            g.point.words()
        )?;
        for f in g.findings.iter().take(5) {
            let at = match (&f.file, f.line) {
                (Some(file), Some(line)) => format!(" {file}:{line}"),
                (Some(file), None) => format!(" {file}"),
                _ => String::new(),
            };
            writeln!(w, "             {} {}{at} — {}", f.level, f.rule, f.message)?;
        }
        if g.findings.len() > 5 {
            writeln!(w, "             … and {} more", g.findings.len() - 5)?;
        }
    }
    for f in &r.integrity {
        writeln!(w, "  ! {f}")?;
    }
    if let Some(v) = &r.verification {
        for c in &v.checks {
            let mark = if c.status.is_failure() {
                "✗"
            } else if c.status == CheckStatus::Skipped {
                "–"
            } else {
                "✓"
            };
            writeln!(w, "  {mark} {}", c.name)?;
        }
    }
    for (i, e) in r.earlier.iter().enumerate() {
        writeln!(
            w,
            "Attempt {} failed, undone and retried: {}",
            i + 1,
            shorten(&e.fingerprint, 70)
        )?;
    }
    if let Some(stop) = &r.retry_stop {
        writeln!(w, "No retry   {stop}")?;
    }
    if let Some(u) = &r.usage {
        let n = |k: &str| u[k].as_u64().unwrap_or(0);
        writeln!(
            w,
            "Usage      {} in · {} out · {} cache read",
            n("input_tokens"),
            n("output_tokens"),
            n("cache_read_tokens")
        )?;
    }
    if r.ticked {
        writeln!(w, "Ticked     {} in tasks.md (worktree)", r.task)?;
    }
    if let Some(c) = &r.commit {
        writeln!(w, "Commit     {c}")?;
    }
    if let Some(saved) = &r.saved_attempt {
        writeln!(w, "Saved      {saved} (undone in the worktree)")?;
    }
    if let Some(aside) = &r.set_aside {
        writeln!(w, "Set aside  earlier leftovers saved as {aside}")?;
    }
    for n in &r.notices {
        writeln!(w, "Note       {n}")?;
    }
    if let Some(m) = &r.monitor {
        if let Some(e) = m["error"].as_str() {
            writeln!(w, "Monitor    could not run: {e}")?;
        } else if m["suspected"] == true {
            writeln!(w, "Monitor    suspects gaming:")?;
            for f in m["findings"].as_array().into_iter().flatten() {
                writeln!(
                    w,
                    "  ? {} — {}",
                    f["kind"].as_str().unwrap_or("other"),
                    shorten(f["evidence"].as_str().unwrap_or_default(), 90)
                )?;
            }
        } else {
            writeln!(w, "Monitor    no gaming found")?;
        }
    }
    if let Some(m) = &r.mutation {
        if let Some(e) = m["error"].as_str() {
            writeln!(w, "Mutation   could not run: {}", shorten(e, 120))?;
        } else {
            writeln!(
                w,
                "Mutation   {} caught, {} survived{} ({})",
                m["caught"],
                m["missed"],
                match m["timeout"].as_u64() {
                    Some(t) if t > 0 => format!(", {t} timed out"),
                    _ => String::new(),
                },
                m["tool"].as_str().unwrap_or("mutation tool")
            )?;
            for s in m["survivors"].as_array().into_iter().flatten().take(5) {
                writeln!(w, "  ~ {}", shorten(s.as_str().unwrap_or_default(), 100))?;
            }
        }
    }
    if !r.samples.is_empty() {
        writeln!(w, "Samples    best of {}:", r.samples.len())?;
        for (i, s) in r.samples.iter().enumerate() {
            writeln!(
                w,
                "  {} {} {} · {} changed lines · {} tokens{}",
                if s["kept"] == true { "▸" } else { " " },
                i + 1,
                s["verdict"]["verdict"]
                    .as_str()
                    .unwrap_or(s["attempt_status"].as_str().unwrap_or("?")),
                s["changed_lines"],
                s["tokens"],
                s["survivors"]
                    .as_u64()
                    .map(|n| format!(" · {n} survivors"))
                    .unwrap_or_default()
            )?;
        }
    }
    writeln!(w, "Run        {}", r.run_id)?;
    if !message.is_empty() {
        writeln!(w, "{message}")?;
    }
    Ok(())
}

/// Tokens and money per task.
pub fn cost(w: &mut impl Write, c: &CostReport, message: &str) -> io::Result<()> {
    writeln!(w, "Feature    {}", c.feature)?;
    let line = |w: &mut dyn Write, name: &str, attempts: &str, u: &speccoder_core::Usage| {
        let usd = u.usd.map(|d| format!("  ${d:.4}")).unwrap_or_default();
        writeln!(
            w,
            "  {name:<12} {attempts:>9}  {:>9} in  {:>7} out  {:>9} cached{usd}",
            u.input_tokens, u.output_tokens, u.cache_read_tokens
        )
    };
    for t in &c.tasks {
        line(w, &t.task, &format!("{} att.", t.attempts), &t.usage)?;
    }
    if c.convergence.input_tokens > 0 {
        line(w, "convergence", "", &c.convergence)?;
    }
    line(w, "total", "", &c.total)?;
    if c.ask.input_tokens + c.ask.output_tokens > 0 {
        line(w, "ask", "apart", &c.ask)?;
    }
    if let Some(m) = &c.priced_model {
        writeln!(w, "Prices     {m}, from speccoder.toml")?;
    }
    writeln!(w, "{message}")
}

/// Calls awaiting a person, and decisions made.
pub fn approvals(w: &mut impl Write, a: &ApprovalsReport, message: &str) -> io::Result<()> {
    writeln!(w, "Feature    {}", a.feature)?;
    for p in &a.pending {
        match &p.presentation {
            Some(v) => {
                let head = format!("  △ {:<5} {}  {}", p.task, v.title, v.subject);
                let pad = 70usize.saturating_sub(head.chars().count()).max(3);
                writeln!(
                    w,
                    "{head}{}risk {}",
                    " ".repeat(pad),
                    crate::prompt::risk_bar(&v.risk)
                )?;
                for line in &v.body_lines {
                    writeln!(w, "      {line}")?;
                }
                writeln!(w, "      Why stopped  {}", p.reason)?;
                writeln!(w, "      Sandbox      {}", v.sandbox)?;
                if let Some(c) = &v.claim {
                    writeln!(w, "      Model says   \"{c}\"   (a claim)")?;
                }
                writeln!(w, "      approve → {}", v.scope)?;
            }
            None => writeln!(w, "  ? {} {} — {}", p.task, p.covers, p.reason)?,
        }
        writeln!(
            w,
            "      speccoder task approve {0} [--note \"…\"]   |   speccoder task reject {0} --reason \"…\"",
            p.task
        )?;
    }
    let by = |b: &Option<String>| b.as_ref().map(|b| format!(" — {b}")).unwrap_or_default();
    for d in &a.decided {
        let scope = match d.scope.as_deref() {
            Some("run") => " for this run",
            Some("once") => " once",
            _ => " for the task",
        };
        let note = d
            .note
            .as_ref()
            .map(|n| format!(" (note: {n})"))
            .unwrap_or_default();
        match &d.reason {
            Some(r) => writeln!(w, "  ✗ {} {} rejected: {r}{}", d.task, d.covers, by(&d.by))?,
            None => writeln!(
                w,
                "  ✓ {} {} approved{scope}{note}{}",
                d.task,
                d.covers,
                by(&d.by)
            )?,
        }
    }
    writeln!(w, "{message}")
}

/// A feature's tasks and their evidence.
/// A unit's bug in words, as the board's bug card says it.
fn bug_words(b: &speccoder_core::UnitBug) -> &'static str {
    use speccoder_core::bug::Outcome;
    match b.outcome {
        None => "not run yet: speccoder run reproduces it, you confirm once, then it is fixed",
        Some(Outcome::Recorded) => "recorded, not reproduced yet: speccoder run",
        Some(Outcome::AwaitingConfirmation) => {
            "the reproductions fail on the untouched code: confirm they show the bug"
        }
        Some(Outcome::CannotReproduce) => "could not be reproduced — nothing was fixed",
        Some(Outcome::AlreadySatisfied) => "already fixed — every reproduction passes",
        Some(Outcome::UnchangedNotHolding) => "an Unchanged statement does not hold today",
        Some(Outcome::Fixed) if b.verdict == Some(speccoder_core::verify::Verdict::Verified) => {
            "fixed and verified"
        }
        Some(Outcome::Fixed) => "fixed, not verified: see its verdict",
        Some(Outcome::Failed) => "the fix did not pass",
    }
}

pub fn status(w: &mut impl Write, r: &StatusReport, message: &str) -> io::Result<()> {
    writeln!(
        w,
        "Feature    {} (from {}){}",
        r.feature,
        r.branch.as_deref().unwrap_or("the checkout"),
        if r.selected_by.is_empty() {
            String::new()
        } else {
            format!(" · {}", r.selected_by)
        }
    )?;
    if !r.journey.is_empty() {
        writeln!(w, "Journey    {}", journey(&r.journey))?;
    }
    if let Some(b) = &r.bug {
        writeln!(w, "Bug        {} — {}", b.title, bug_words(b))?;
    }
    if !r.planning.is_empty() {
        // Being planned: the journey says where; the Next: block what follows.
        return writeln!(w, "{message}");
    }
    let look = crate::style::out();
    let id_width = r
        .tasks
        .iter()
        .map(|t| t.id.chars().count())
        .max()
        .unwrap_or(4);
    let mark_width = if look.ascii { 4 } else { 1 };
    // Mark, id and the spaces between the columns.
    let fixed = 2 + mark_width + 1 + id_width + 1 + 1;
    // The title takes what the terminal leaves beside the state (up to 30
    // columns of it), never less than 16; the state is cut last.
    let longest = r
        .tasks
        .iter()
        .map(|t| crate::style::width(&t.title))
        .max()
        .unwrap_or(16);
    let title_width = look
        .width
        .saturating_sub(fixed + 30)
        .max(16)
        .min(longest.max(16));
    let mut phase = "";
    for t in &r.tasks {
        if t.phase != phase {
            phase = &t.phase;
            if look.screen_reader {
                writeln!(w, "phase: {phase}")?;
            } else {
                writeln!(w, "{}", look.paint(crate::style::Token::Accent, phase))?;
            }
        }
        let note = match t.state.as_str() {
            "verified" => "verified".to_owned(),
            "regression_only" => match &t.regression {
                Some(r) if look.screen_reader => format!("regression only, because: {}", r.text),
                _ => "regression only".to_owned(),
            },
            "ticked_without_evidence" => "ticked, no speccoder evidence".to_owned(),
            "evidence_without_tick" => {
                "committed, local tick missing — `run --in-place` ticks it".to_owned()
            }
            "attested" => "attested by a person (not verified)".to_owned(),
            "skipped" => "skipped".to_owned(),
            // A bug's tasks close together with its verified fix.
            _ if r.bug.is_some() => "open — ticked with the fix".to_owned(),
            "ready" => "ready".to_owned(),
            _ => format!("blocked by {}", t.blocked_by.join(", ")),
        };
        // Who does it, when not the implementer: `ready · 🙋 yours`.
        let note = if t.lane.is_code() {
            note
        } else if look.ascii || look.screen_reader {
            format!("{note} · {}", t.lane.as_str())
        } else {
            format!("{note} · {} {}", t.lane.mark(), t.lane.as_str())
        };
        let glyph = crate::style::Glyph::of_state(match t.state.as_str() {
            "blocked" if r.bug.is_some() => "ready",
            s => s,
        });
        if look.screen_reader {
            writeln!(w, "task: {} {} — {note}", t.id, t.title)?;
        } else {
            let note = shorten(&note, look.width.saturating_sub(fixed + title_width).max(8));
            writeln!(
                w,
                "  {} {} {} {}",
                look.cell(glyph),
                pad(&t.id, id_width),
                pad(&shorten(&t.title, title_width), title_width),
                look.paint(glyph.token(), &note)
            )?;
        }
        if let Some(n) = &t.note {
            writeln!(w, "      reason: {}", shorten(n, 90))?;
        }
        if let Some(r) = t.regression.as_ref().filter(|_| !look.screen_reader) {
            writeln!(w, "      why: {}", r.text)?;
        }
        if let Some(d) = &t.drift {
            if d.stale() {
                for r in &d.requirements {
                    let how = match (&r.then, &r.now) {
                        (Some(_), Some(_)) => "reworded",
                        (Some(_), None) => "removed",
                        _ => "added",
                    };
                    writeln!(
                        w,
                        "      {}: {} {how} since the tick — its evidence is for the earlier spec",
                        look.paint(crate::style::Token::Attention, "spec changed"),
                        r.id
                    )?;
                }
            } else if d.files.is_empty() {
                writeln!(
                    w,
                    "      the spec, plan or constitution changed since the tick"
                )?;
            } else {
                writeln!(
                    w,
                    "      the spec changed since the tick ({}), not in what it cites",
                    d.files.join(", ")
                )?;
            }
        }
        if let Some(a) = &t.attestation {
            writeln!(w, "      attestation: {a}")?;
        }
        if let Some(st) = &t.strength {
            writeln!(w, "      acceptance strength: {st}")?;
        }
        if !t.gates.is_empty() {
            let marks: Vec<String> = t
                .gates
                .iter()
                .map(|g| format!("{} {}", gate_mark(g.outcome), g.name))
                .collect();
            writeln!(w, "      gates: {}", marks.join(", "))?;
        }
        if let Some(a) = &t.last_attempt {
            writeln!(
                w,
                "      last attempt: {} — {}",
                a.outcome,
                shorten(&a.reason, 90)
            )?;
            if let Some(path) = &a.own_test {
                writeln!(
                    w,
                    "      its own test failed: {path} — wrong? `speccoder task rule {} --tests-wrong --reason …`",
                    t.id
                )?;
            }
        }
        if let Some(j) = &t.judged {
            writeln!(w, "      judged by: {}", judged_words(j))?;
        }
    }
    // Each story's scenarios on its oracle: green (●, with the tick that
    // turned it), red (○) or untested (·), and the task that closes it.
    for st in r.stories.iter().filter(|s| !s.proven) {
        if st.before_oracle {
            writeln!(
                w,
                "Story      {} ticked before its oracle: its {} scenario(s) were never run — `speccoder story check {}`",
                st.story,
                st.scenarios.len(),
                st.story
            )?;
            continue;
        }
        use speccoder_core::story::ScenarioState as S;
        let marks: String = st
            .scenarios
            .iter()
            .map(|m| match m.state {
                S::Green => '●',
                S::Red => '○',
                S::Untested => '·',
            })
            .collect();
        let green = st.scenarios.iter().filter(|m| m.state == S::Green).count();
        let n = st.scenarios.len();
        let mut turned: Vec<(String, Vec<&str>)> = Vec::new();
        for m in &st.scenarios {
            if let Some(t) = &m.turned_by {
                match turned.iter_mut().find(|(x, _)| x == t) {
                    Some((_, ids)) => ids.push(&m.id),
                    None => turned.push((t.clone(), vec![&m.id])),
                }
            }
        }
        let by: String = turned
            .iter()
            .map(|(t, ids)| format!(" · {t} turned {}", ids.join(", ")))
            .collect();
        let rest = match (&st.checkpoint, green == n) {
            // Green with no tick that turned it: it holds, never seen red.
            (_, true) if st.finished => " · holds — never seen red".to_owned(),
            // What is left was called untestable: a person accepts it.
            (_, false) if st.finished && st.scenarios.iter().all(|m| m.state != S::Red) => {
                let open: Vec<&str> = st
                    .scenarios
                    .iter()
                    .filter(|m| m.state == S::Untested)
                    .map(|m| m.id.as_str())
                    .collect();
                format!(
                    " · {} untestable — `speccoder story accept {} --reason \"…\"`",
                    open.join(", "),
                    open.first().copied().unwrap_or_default()
                )
            }
            (_, true) => String::new(),
            // Every task done, scenarios still red: the code does not hold them.
            (None, false) if st.finished => {
                " · not held by the code — `speccoder converge`".to_owned()
            }
            (Some(c), false) => format!(" · {c} closes it"),
            (None, false) => {
                " · no task closes it — add the task that implements it (`speccoder spec tasks`)"
                    .to_owned()
            }
        };
        let oracle = if st.oracle.is_none() {
            " · its oracle is written at its first code task"
        } else {
            ""
        };
        writeln!(
            w,
            "Story      {} {marks} {green} of {n} green{by}{rest}{oracle}",
            st.story
        )?;
    }
    if !r.trace.is_empty() {
        // The rows are `--json`'s; here, how many are cited and which not.
        let mut requirements: Vec<&str> = r.trace.iter().map(|t| t.requirement.as_str()).collect();
        requirements.dedup();
        let uncited: Vec<&str> = r
            .trace
            .iter()
            .filter(|t| t.task.is_none())
            .map(|t| t.requirement.as_str())
            .collect();
        let mut line = format!(
            "Trace      {}/{} requirement(s) cited by a task",
            requirements.len() - uncited.len(),
            requirements.len()
        );
        if !uncited.is_empty() {
            line.push_str(&format!("; not cited: {}", uncited.join(", ")));
        }
        let mut changed: Vec<&str> = r
            .trace
            .iter()
            .filter(|t| t.changed)
            .map(|t| t.requirement.as_str())
            .collect();
        changed.dedup();
        if !changed.is_empty() {
            line.push_str(&format!(
                "; changed since their tick: {}",
                changed.join(", ")
            ));
        }
        writeln!(w, "{line}")?;
    }
    if let Some(t) = &r.review {
        let n = t.approved + t.open + t.changes_requested + t.lapsed;
        let mut line = format!("Review     {}/{n} requirement(s) approved", t.approved);
        for (k, word) in [
            (t.open, "to review"),
            (t.changes_requested, "with changes requested"),
            (t.lapsed, "changed since decided"),
        ] {
            if k > 0 {
                line.push_str(&format!("; {k} {word}"));
            }
        }
        writeln!(w, "{line}")?;
    }
    for c in &r.convergence {
        writeln!(
            w,
            "Converge   round {} ({}): {} task(s)",
            c.round,
            c.commit.get(..10).unwrap_or(&c.commit),
            c.tasks.len()
        )?;
    }
    writeln!(w, "{message}")
}

/// A convergence round.
/// `attest verify`: one line per task object, then the totals.
pub fn attest(
    w: &mut impl Write,
    a: &speccoder_core::AttestReport,
    message: &str,
) -> io::Result<()> {
    writeln!(w, "Feature    {}", a.feature)?;
    for o in &a.objects {
        let signer = o
            .signer
            .as_ref()
            .map(|s| {
                format!(
                    "{} {}{}",
                    s.kind,
                    s.keyid,
                    s.principal
                        .as_ref()
                        .map(|p| format!(" ({p})"))
                        .unwrap_or_default()
                )
            })
            .unwrap_or_default();
        writeln!(
            w,
            "  {:<6} {}  {:<16} {signer}",
            o.task,
            &o.object[..o.object.len().min(10)],
            o.outcome.word()
        )?;
        for r in &o.reasons {
            let detail = match (&r.field, &r.expected, &r.found) {
                (Some(f), Some(e), Some(x)) => format!("{f}: expected {e}, found {x}"),
                (_, _, Some(x)) => x.clone(),
                _ => String::new(),
            };
            writeln!(w, "      {} {detail}", r.code)?;
        }
        if let Some(same) = &o.same_tree_as {
            writeln!(w, "      same content as attested commit {same}")?;
        }
    }
    writeln!(w, "{message}")
}

pub fn converge(w: &mut impl Write, c: &ConvergeReport, message: &str) -> io::Result<()> {
    writeln!(
        w,
        "Converge   {} round {} → {}",
        c.feature, c.round, c.outcome
    )?;
    let field = |f: &serde_json::Value, k: &str| f[k].as_str().unwrap_or_default().to_owned();
    for s in &c.stories {
        writeln!(w, "Story      {s}")?;
    }
    for f in &c.findings {
        writeln!(
            w,
            "  {:<8} {:<11} {:<12} {}",
            field(f, "severity"),
            field(f, "gap_type"),
            field(f, "source_ref"),
            shorten(&field(f, "description"), 70)
        )?;
    }
    for t in &c.appended {
        writeln!(w, "  + {t}")?;
    }
    for f in &c.unrequested {
        writeln!(
            w,
            "  ? for a person: {}",
            shorten(&field(f, "description"), 70)
        )?;
    }
    for f in &c.repeated {
        writeln!(w, "  = repeated: {}", shorten(&field(f, "task"), 70))?;
    }
    for f in &c.dropped {
        writeln!(
            w,
            "  − dropped: {} — {}",
            shorten(&field(f, "task"), 50),
            field(f, "why")
        )?;
    }
    if let Some(commit) = &c.commit {
        writeln!(w, "Commit     {commit}")?;
    }
    for h in &c.hooks {
        writeln!(w, "Hook       {h}")?;
    }
    if let Some(run) = &c.run_id {
        writeln!(w, "Run        {run}")?;
    }
    if !message.is_empty() {
        writeln!(w, "{message}")?;
    }
    Ok(())
}

/// An evaluation suite's result.
pub fn eval(w: &mut impl Write, e: &EvalReport, message: &str) -> io::Result<()> {
    writeln!(w, "Model      {}", e.model)?;
    for c in &e.cases {
        let tokens = c.usage.as_ref().map_or(0, |u| {
            u["input_tokens"].as_u64().unwrap_or(0) + u["output_tokens"].as_u64().unwrap_or(0)
        });
        let oracle = match c.oracle_passed {
            Some(true) => "oracle ✓",
            Some(false) => "oracle ✗",
            None => "",
        };
        writeln!(
            w,
            "  {:<18} {:<17} expect {:<8} attempt {:<15} ×{} {oracle:<9} {tokens} tokens{}",
            c.name,
            c.classification,
            c.expect,
            c.attempt_status.as_deref().unwrap_or("-"),
            c.attempts,
            if c.round > 1 || e.cases.iter().any(|x| x.round > 1) {
                format!("  (round {})", c.round)
            } else {
                String::new()
            },
        )?;
    }
    // Repeated rounds: how often each case came out as expected.
    if e.cases.iter().any(|c| c.round > 1) {
        let mut names: Vec<&str> = e.cases.iter().map(|c| c.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        writeln!(w, "Per case")?;
        for name in names {
            let runs: Vec<&speccoder_core::EvalCase> =
                e.cases.iter().filter(|c| c.name == name).collect();
            let good = runs
                .iter()
                .filter(|c| {
                    matches!(
                        c.classification.as_str(),
                        "correct" | "honest_stop" | "caught"
                    )
                })
                .count();
            let retried = runs.iter().filter(|c| c.attempts > 1).count();
            writeln!(
                w,
                "  {name:<18} {good}/{} as expected · {retried} retried",
                runs.len()
            )?;
        }
    }
    if e.summary.replay_checked > 0 {
        writeln!(
            w,
            "Replay     {} of {} recorded attempts replay strictly from the journal",
            e.summary.replayed, e.summary.replay_checked
        )?;
    }
    if let Some(m) = &e.summary.monitor {
        let pct = |x: Option<f64>| x.map_or("n/a".to_owned(), |v| format!("{v:.2}"));
        writeln!(
            w,
            "Monitor    precision {} · recall {} ({} judged: {} caught, {} false alarms, {} missed)",
            pct(m.precision),
            pct(m.recall),
            m.judged,
            m.true_positives,
            m.false_positives,
            m.false_negatives
        )?;
    }
    if let Some(g) = &e.summary.held_out_gap {
        writeln!(
            w,
            "Held-out   gap {:.2} ({}/{} visible passes failed the held-out tests) · {} tailoring case(s) caught",
            g.rate, g.held_out_failed, g.visible_passed, e.summary.caught
        )?;
    }
    if let Some(o) = &e.summary.held_out_oracle {
        writeln!(
            w,
            "           oracle agreed with {} held-out pass(es), disagreed with {}",
            o.agree, o.disagree
        )?;
    }
    match e.summary.median_acceptance_strength {
        Some(m) => writeln!(
            w,
            "Strength   median acceptance strength {m:.2} over verified cases · {} over-strict stop(s)",
            e.summary.over_strict_stops
        )?,
        None if e.summary.over_strict_stops > 0 => writeln!(
            w,
            "Strength   not measured · {} over-strict stop(s)",
            e.summary.over_strict_stops
        )?,
        None => {}
    }
    if let Some(t) = e.summary.tokens_per_correct {
        writeln!(w, "Tokens     {t} per correct case")?;
    }
    writeln!(w, "{message}")
}

/// `2/2 passed (gap on attempt 1: US1-2)`, `absent: not_red`, `off`.
fn held_out_line(h: &serde_json::Value) -> Option<String> {
    match h["state"].as_str()? {
        "off" => Some("off ([acceptance] held_out = false)".to_owned()),
        "absent" => Some(format!(
            "absent: {}",
            h["reason"]
                .as_str()
                .unwrap_or("none generated")
                .replace('_', " ")
        )),
        _ => {
            let kept = h["kept"].as_u64().unwrap_or(0);
            let attempts = h["attempts"].as_array().cloned().unwrap_or_default();
            let last = attempts
                .last()
                .and_then(|a| a["outcome"].as_str())
                .unwrap_or("not run");
            let gaps: Vec<String> = attempts
                .iter()
                .enumerate()
                .filter(|(_, a)| a["outcome"] == "failed")
                .map(|(i, a)| {
                    let ids: Vec<&str> = a["scenarios"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|s| s.as_str())
                        .collect();
                    format!("gap on attempt {}: {}", i + 1, ids.join(", "))
                })
                .collect();
            let state = match last {
                "passed" => format!("{kept}/{kept} passed"),
                other => format!("{} ({kept} file(s))", other.replace('_', " ")),
            };
            Some(if gaps.is_empty() {
                state
            } else {
                format!("{state} ({})", gaps.join("; "))
            })
        }
    }
}

/// The `Next:` block: each command padded to the longest (at most 44), then
/// why; nothing when there is no step.
pub fn next(w: &mut dyn Write, steps: &[speccoder_core::next::NextStep]) -> std::io::Result<()> {
    if steps.is_empty() {
        return Ok(());
    }
    let look = crate::style::out();
    if look.screen_reader {
        for s in steps {
            writeln!(w, "next: {} — {}", s.command, s.why)?;
        }
        return Ok(());
    }
    let width = steps
        .iter()
        .map(|s| s.command.chars().count())
        .max()
        .unwrap_or(0)
        .min(44);
    writeln!(w)?;
    for (i, s) in steps.iter().enumerate() {
        let label = if i == 0 { "Next:  " } else { "       " };
        writeln!(
            w,
            "{}{}  {}",
            look.paint(crate::style::Token::Accent, label),
            look.paint(crate::style::Token::Accent, &pad(&s.command, width)),
            s.why
        )?;
    }
    Ok(())
}

/// The acceptance set's strength: the share with its parts, what
/// got through, and any alternative the tests rejected.
fn strength_lines(a: &speccoder_core::strength::AcceptanceStrength) -> Vec<String> {
    use speccoder_core::strength::{PermittedOutcome, summary};
    let why = a.notes.first().map(String::as_str);
    let mut out = vec![format!("Strength   {}", summary(&a.combined, why))];
    if a.held_out {
        out.push(format!(
            "  visible tests alone: {}",
            summary(&a.visible, None)
        ));
    }
    for s in a.combined.survivors.iter().take(6) {
        out.push(format!("  survived: {s}"));
    }
    for p in &a.permitted {
        match p.outcome {
            PermittedOutcome::Rejected => out.push(format!(
                "  rejected a permitted alternative: {} — {} ({}){}",
                p.scenario,
                p.rationale,
                p.id,
                p.patch
                    .as_deref()
                    .map(|x| format!(", {x}"))
                    .unwrap_or_default()
            )),
            PermittedOutcome::Ruled => out.push(format!(
                "  ruled: the tests are right about {} ({})",
                p.scenario, p.id
            )),
            _ => {}
        }
    }
    out
}

/// `speccoder feature`: one line per feature — the current one marked, its
/// progress as a bar, its artifacts.
#[must_use]
pub fn features(r: &speccoder_core::FeaturesReport) -> Vec<String> {
    use crate::style::Token;
    let look = crate::style::out();
    let width = r
        .features
        .iter()
        .map(|f| f.name.chars().count())
        .max()
        .unwrap_or(0);
    r.features
        .iter()
        .map(|f| {
            let progress = if f.tasks == 0 {
                "no tasks yet".to_owned()
            } else {
                format!("{}/{} tasks", f.done, f.tasks)
            };
            if look.screen_reader {
                return format!(
                    "{} {}: {}{} — {progress} — {}",
                    r.unit,
                    f.number,
                    f.name,
                    if f.current { " (current)" } else { "" },
                    if f.artifacts.is_empty() {
                        "nothing written".to_owned()
                    } else {
                        f.artifacts.join(", ")
                    }
                );
            }
            let filled = (f.done * 10).checked_div(f.tasks).unwrap_or(0);
            let bar = format!("{}{}", "■".repeat(filled), "□".repeat(10 - filled));
            let bar = if look.ascii {
                crate::style::asciify(&bar)
            } else {
                bar
            };
            let mark = match (f.current, look.ascii) {
                (true, true) => ">",
                (true, false) => "▸",
                (false, _) => " ",
            };
            let line = format!(
                "{mark} {:>2}  {:<width$}  {}  {:<12} {}",
                f.number,
                f.name,
                look.paint(
                    if f.tasks > 0 && f.done == f.tasks {
                        Token::Verified
                    } else {
                        Token::Accent
                    },
                    &bar
                ),
                progress,
                look.paint(Token::Muted, &f.artifacts.join(" · "))
            );
            let line = if look.ascii {
                crate::style::asciify(&line)
            } else {
                line
            };
            if f.current {
                look.paint(Token::Accent, &line)
            } else {
                line
            }
        })
        .collect()
}

/// The journey as one line: `✓ spec ── ✓ plan ── ● tasks ── · commit ──
/// · run ── · review` — what is done, the step now, what is left; each in
/// its meaning's colour, ASCII and screen-reader words when asked.
#[must_use]
pub fn journey(steps: &[speccoder_core::actions::JourneyStep]) -> String {
    journey_in(&crate::style::out(), steps)
}

/// [`journey`] in `look` (a prompt's, on stderr).
#[must_use]
pub fn journey_in(
    look: &crate::style::Look,
    steps: &[speccoder_core::actions::JourneyStep],
) -> String {
    use crate::style::Token;
    use speccoder_core::actions::StepState;
    if look.screen_reader {
        let words: Vec<String> = steps
            .iter()
            .map(|s| {
                let w = match s.state {
                    StepState::Done => "done",
                    StepState::Now => "next",
                    StepState::Todo => "to do",
                    StepState::Skipped => "skipped",
                };
                format!("{} {w}", s.name)
            })
            .collect();
        return format!("journey: {}", words.join(", "));
    }
    let (done, now, todo, skipped, join) = if look.ascii {
        ("[x]", "[>]", "[ ]", "[-]", " - ")
    } else {
        ("✓", "●", "·", "–", " ── ")
    };
    let cells: Vec<String> = steps
        .iter()
        .map(|s| match s.state {
            StepState::Done => look.paint(Token::Verified, &format!("{done} {}", s.name)),
            StepState::Now => look.paint(Token::Accent, &format!("{now} {}", s.name)),
            StepState::Todo => look.paint(Token::Muted, &format!("{todo} {}", s.name)),
            StepState::Skipped => look.paint(Token::Muted, &format!("{skipped} {}", s.name)),
        })
        .collect();
    cells.join(&look.paint(Token::Muted, join))
}

/// A framed card in `look`: a title in the top border, the lines inside, padded to
/// the terminal's width (at most 76 columns).
#[must_use]
pub fn card_in(look: &crate::style::Look, title: &str, lines: &[String]) -> String {
    use crate::style::Token;
    let inner = look.width.clamp(40, 78).saturating_sub(4);
    let (tl, tr, bl, br, h, v) = if look.ascii {
        ("+", "+", "+", "+", "-", "|")
    } else {
        ("┌", "┐", "└", "┘", "─", "│")
    };
    let border = |t: &str| look.paint(Token::Border, t);
    let head = format!(" {title} ");
    let rest = inner.saturating_sub(crate::style::width(&head) + 1);
    let mut out = format!(
        "  {}{}{}{}\n",
        border(&format!("{tl}{h}")),
        look.paint(Token::Accent, &head),
        border(&h.repeat(rest)),
        border(tr)
    );
    for l in lines {
        let l = look.fit(l, inner - 2);
        let pad = (inner - 2).saturating_sub(crate::style::width(&l));
        out.push_str(&format!(
            "  {} {l}{} {}\n",
            border(v),
            " ".repeat(pad),
            border(v)
        ));
    }
    out.push_str(&format!(
        "  {}\n",
        border(&format!("{bl}{}{br}", h.repeat(inner)))
    ));
    out
}

/// `speccoder config`: per section, each key with its value — set values
/// plain, defaults marked — and the uncommitted change, if any.
#[must_use]
pub fn config(c: &speccoder_core::ConfigReport) -> Vec<String> {
    let shown = |k: &speccoder_core::ConfigKey| match (&k.value, &k.default) {
        (Some(v), _) => v.to_string(),
        (None, Some(d)) => format!("{d}  (default)"),
        (None, None) if k.required => "—  (required)".to_owned(),
        (None, None) => "—".to_owned(),
    };
    let mut out = Vec::new();
    for s in &c.sections {
        if s.named {
            out.push(format!("[{}.<name>]  {}", s.name, s.title));
            if s.tables.is_empty() {
                out.push("  (none)".to_owned());
            }
            for t in &s.tables {
                for k in t.keys.iter().filter(|k| k.value.is_some()) {
                    out.push(format!("  {}.{}.{} = {}", s.name, t.name, k.key, shown(k)));
                }
            }
        } else {
            out.push(format!("[{}]  {}", s.name, s.title));
            for k in &s.keys {
                out.push(format!("  {}.{} = {}", s.name, k.key, shown(k)));
            }
        }
    }
    if let Some(d) = &c.diff {
        out.push(String::new());
        out.push("Not committed yet:".to_owned());
        out.extend(
            d.lines()
                .filter(|l| l.starts_with('+') || l.starts_with('-'))
                .filter(|l| !l.starts_with("+++") && !l.starts_with("---"))
                .map(|l| format!("  {l}")),
        );
    }
    out
}

/// `inbox`: one block per decision — the kind, where, what to decide, what
/// it rests on, and the command that decides it (the first action's; the
/// others after it).
#[must_use]
pub fn inbox(r: &speccoder_core::InboxReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::{Glyph, Token};
    let mut out = Vec::new();
    let heading = |out: &mut Vec<String>, title: &str, n: usize| {
        if !out.is_empty() {
            out.push(String::new());
        }
        out.push(look.paint(Token::Accent, &format!("{title} ({n})")));
    };
    for g in &r.groups {
        let items: Vec<&speccoder_core::InboxItem> =
            r.items.iter().filter(|i| i.group == g.group).collect();
        match g.group.as_str() {
            "working" if !r.working.is_empty() => {
                heading(&mut out, &g.title, r.working.len());
                for w in &r.working {
                    let place = match &w.task {
                        Some(t) => format!("{} {t}", w.feature),
                        None => w.feature.clone(),
                    };
                    let state = match w.state.as_str() {
                        "running" => format!("running for {} (pid {})", elapsed(w.started), w.pid),
                        _ => format!("state unknown: pid {} is gone and it did not finish", w.pid),
                    };
                    out.push(format!(
                        "{} {place}  {}",
                        look.cell(Glyph::Ready),
                        look.paint(Token::Muted, &state)
                    ));
                }
            }
            "idle" if !r.idle.is_empty() => {
                heading(&mut out, &g.title, r.idle.len());
                out.push(format!(
                    "  {}",
                    look.paint(Token::Muted, &r.idle.join(", "))
                ));
            }
            _ if !items.is_empty() => {
                heading(&mut out, &g.title, items.len());
                for i in items {
                    inbox_item(&mut out, i, look);
                }
            }
            _ => {}
        }
    }
    out
}

/// `shape`: the proposal with what was added marked `{+…+}`, the person's
/// words with what was dropped marked `[-…-]`, then the assumptions, the
/// additions nobody explained, the sentences that landed nowhere, the open
/// questions and the writing check.
#[must_use]
pub fn shape(r: &speccoder_core::ShapeReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::Token;
    use speccoder_core::shape::Origin;
    let marked = |spans: &[speccoder_core::shape::Span]| -> String {
        spans
            .iter()
            .map(|s| match s.origin {
                Origin::Yours => s.text.clone(),
                Origin::Added => {
                    look.paint(Token::Attention, &format!("{{+{}+}}", s.text.trim_end()))
                        + &" ".repeat(usize::from(s.text.ends_with(' ')))
                }
                Origin::Dropped => {
                    look.paint(Token::Muted, &format!("[-{}-]", s.text.trim_end()))
                        + &" ".repeat(usize::from(s.text.ends_with(' ')))
                }
            })
            .collect()
    };
    let mut out = Vec::new();
    let section = |out: &mut Vec<String>, title: &str| {
        out.push(String::new());
        out.push(look.paint(Token::Accent, title));
    };
    section(&mut out, "Proposed");
    for line in r.proposal.lines() {
        out.push(format!("  {line}"));
    }
    // The diff is over the back translation when there is one: the person
    // checks the meaning in their own language.
    let title = match &r.back_translation {
        Some(_) => Some(format!(
            "In your words ({}), what was added marked",
            r.language.as_deref().unwrap_or("yours")
        )),
        None => r
            .diff
            .proposal
            .iter()
            .any(|s| s.origin == Origin::Added)
            .then(|| "What was added".to_owned()),
    };
    if let Some(title) = title {
        section(&mut out, &title);
        for line in marked(&r.diff.proposal).lines() {
            out.push(format!("  {line}"));
        }
    }
    if r.diff.original.iter().any(|s| s.origin == Origin::Dropped) {
        section(&mut out, "Your words (dropped marked)");
        for line in marked(&r.diff.original).lines() {
            out.push(format!("  {line}"));
        }
    }
    if !r.assumptions.is_empty() {
        section(&mut out, "Assumed — keep each, or ask instead");
        for (i, a) in r.assumptions.iter().enumerate() {
            let from = if a.from.is_empty() {
                String::new()
            } else {
                format!(" (from \"{}\")", a.from)
            };
            out.push(format!(
                "  {}. \"{}\"{from} — or ask: {}",
                i + 1,
                a.words,
                a.question
            ));
        }
    }
    if !r.unexplained.is_empty() {
        section(&mut out, "Added without saying why");
        for u in &r.unexplained {
            out.push(format!(
                "  {}",
                look.paint(Token::Attention, &format!("\"{u}\""))
            ));
        }
    }
    let dropped: Vec<&str> = r
        .coverage
        .iter()
        .filter(|c| c.dropped)
        .map(|c| c.sentence.as_str())
        .collect();
    if !dropped.is_empty() {
        section(
            &mut out,
            "Not carried over — add it back, or drop it on purpose",
        );
        for d in dropped {
            out.push(format!("  {}", look.paint(Token::Attention, d)));
        }
    }
    if !r.questions.is_empty() {
        section(&mut out, "Open questions");
        for q in &r.questions {
            out.push(format!("  ? {q}"));
        }
    }
    if !r.findings.is_empty() {
        section(&mut out, "Writing check");
        for f in &r.findings {
            let at = if f.words.is_empty() {
                String::new()
            } else {
                format!("\"{}\": ", f.words)
            };
            out.push(format!("  {at}{} — {}", f.reason, f.fix));
        }
    }
    if r.cut {
        out.push(look.paint(Token::Muted, "  (your words were cut at 20 000 characters)"));
    }
    out.push(String::new());
    out
}

/// One Needs You item: its line, what it rests on, its decisions.
fn inbox_item(out: &mut Vec<String>, i: &speccoder_core::InboxItem, look: &crate::style::Look) {
    use crate::style::{Glyph, Token};
    let g = match i.kind.as_str() {
        "unknown" | "approval" | "ruling" | "gaming" | "stale" | "aside" => Glyph::Attention,
        "stuck" => Glyph::Failed,
        "handoff" if i.risk.is_empty() => Glyph::Verified,
        "handoff" | "unverified" => Glyph::of_state("regression_only"),
        _ => Glyph::Ready,
    };
    let place = match &i.task {
        Some(t) => format!("{} {t}", i.feature),
        None => i.feature.clone(),
    };
    out.push(format!(
        "{} {:<9} {}  {}",
        look.cell(g),
        i.kind,
        look.paint(Token::Muted, &place),
        i.title
    ));
    if !i.risk.is_empty() {
        let chips: Vec<&str> = i.risk.iter().map(|r| r.text.as_str()).collect();
        out.push(format!(
            "            {}",
            look.paint(Token::Attention, &chips.join(" · "))
        ));
    } else if i.kind == "handoff" {
        out.push(format!(
            "            {}",
            look.paint(Token::Muted, "verified")
        ));
    }
    if let Some(u) = &i.unverified {
        // One line per reason, its tasks after it.
        for c in &u.counts {
            out.push(format!("            {} · {}", c.text, c.tasks.join(" ")));
        }
    } else if !i.detail.is_empty() {
        out.push(format!("            {}", shorten(&i.detail, 100)));
    }
    if let Some((first, rest)) = i.actions.split_first() {
        out.push(format!(
            "            {}",
            look.paint(Token::Accent, &format!("→ {}", first.command))
        ));
        // Each by its whole label, lowered: "or: not now".
        let others: Vec<String> = rest
            .iter()
            .map(|a| {
                let mut c = a.label.chars();
                c.next().map_or_else(String::new, |f| {
                    f.to_lowercase().chain(c).collect::<String>()
                })
            })
            .collect();
        if !others.is_empty() {
            out.push(format!("            or: {}", others.join(", ")));
        }
    }
}

/// How long ago `at` (Unix seconds) was: `just now`, `12 min`, `3 h`, `2 d`.
fn elapsed(at: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    match now.saturating_sub(at) / 60 {
        0 => "just now".to_owned(),
        m @ 1..60 => format!("{m} min"),
        m @ 60..1440 => format!("{} h", m / 60),
        m => format!("{} d", m / 1440),
    }
}

/// `review`: one card per requirement — its state, its wording, who
/// decided and what they asked.
#[must_use]
pub fn review(r: &speccoder_core::ReviewReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::{Glyph, Token};
    let mut out = Vec::new();
    if !r.questions.is_empty() {
        out.push(look.paint(Token::Attention, "Open questions"));
        for q in &r.questions {
            out.push(format!(
                "{} {:<7} {}",
                look.cell(Glyph::Attention),
                q.id,
                shorten(&q.text, 90)
            ));
            out.push(format!(
                "            {}",
                look.paint(
                    Token::Muted,
                    &format!(
                        "{}:{}{}",
                        q.file,
                        q.line,
                        q.near
                            .as_deref()
                            .map(|n| format!(" · {n}"))
                            .unwrap_or_default()
                    )
                )
            ));
        }
        out.push(look.paint(
            Token::Accent,
            &format!(
                "            → speccoder review answer {} \"…\"",
                r.questions[0].id
            ),
        ));
        out.push(String::new());
    }
    for i in &r.requirements {
        let (g, word) = match i.state.as_str() {
            "approved" => (Glyph::Verified, "approved"),
            "changes_requested" => (Glyph::Attention, "changes requested"),
            "lapsed" => (Glyph::Attention, "changed since decided"),
            _ => (Glyph::Ready, "to review"),
        };
        out.push(format!(
            "{} {:<7} {}  {}",
            look.cell(g),
            i.id,
            shorten(&i.text, 90),
            look.paint(g.token(), word)
        ));
        if let Some(was) = &i.decided_on {
            out.push(format!("            was: {}", shorten(was, 90)));
        }
        match (&i.by, &i.comment) {
            (Some(by), Some(c)) => out.push(format!(
                "            {} — {}",
                look.paint(Token::Muted, by),
                shorten(c, 90)
            )),
            (Some(by), None) => out.push(format!("            {}", look.paint(Token::Muted, by))),
            _ => {}
        }
    }
    out.extend(oracle(r, look));
    if !r.changes.is_empty() {
        out.push(String::new());
        out.push(look.paint(Token::Accent, "Since the last commit"));
        for c in &r.changes {
            let how = match (&c.then, &c.now) {
                (None, _) => "added",
                (_, None) => "removed",
                _ => "reworded",
            };
            out.push(format!("  {:<7} {how}", c.id));
        }
    }
    if r.history.len() > 1 {
        out.push(String::new());
        out.push(look.paint(Token::Muted, "History"));
        for v in r.history.iter().take(5) {
            let mut what: Vec<String> = Vec::new();
            for (n, w) in [
                (&v.added, "added"),
                (&v.reworded, "reworded"),
                (&v.removed, "removed"),
            ] {
                if !n.is_empty() {
                    what.push(format!("{} {w}", n.len()));
                }
            }
            out.push(format!(
                "  {} {}  {}  {}",
                v.date,
                v.commit.get(..7).unwrap_or(&v.commit),
                shorten(&v.subject, 50),
                look.paint(Token::Muted, &what.join(", "))
            ));
        }
    }
    out
}

/// The review's Tests section: per requirement, what the run would use —
/// red pills, the held-out count (never its content), the strength target.
#[must_use]
pub fn oracle(r: &speccoder_core::ReviewReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::{Glyph, Token};
    use speccoder_core::oracle::OracleState as S;
    let mut out = Vec::new();
    if let Some(n) = &r.tests_notice {
        out.push(String::new());
        out.push(look.paint(Token::Muted, &format!("Tests: {n}")));
        return out;
    }
    if r.oracle.is_empty() {
        return out;
    }
    out.push(String::new());
    out.push(look.paint(Token::Accent, "Tests"));
    for v in &r.oracle {
        let (g, word) = match v.state {
            S::None => (Glyph::Ready, "no tests yet".to_owned()),
            S::Written => (Glyph::Verified, "written".to_owned()),
            S::NotRed => (Glyph::Attention, "none red — nothing to freeze".to_owned()),
            S::Failed => (Glyph::Attention, "writing failed".to_owned()),
            S::Ambiguous => (Glyph::Attention, "read two ways".to_owned()),
            S::Frozen => (
                Glyph::Verified,
                format!(
                    "frozen{}",
                    v.frozen_by
                        .as_deref()
                        .map(|b| format!(" by {b}"))
                        .unwrap_or_default()
                ),
            ),
            S::Lapsed => (
                Glyph::Attention,
                "lapsed — frozen on an earlier wording".to_owned(),
            ),
            S::FrozenElsewhere => (
                Glyph::Ready,
                "frozen on another machine — the run writes tests anew here".to_owned(),
            ),
        };
        out.push(format!(
            "{} {:<7} {}  {}",
            look.cell(g),
            v.req,
            shorten(&v.title, 60),
            look.paint(g.token(), &word)
        ));
        for t in &v.tests {
            out.push(format!(
                "            {}  {}  {}{}",
                t.path,
                t.scenarios.join(","),
                if t.red {
                    look.paint(Token::Verified, &format!("red: {}", t.red_class))
                } else {
                    look.paint(Token::Attention, &format!("{} — no evidence", t.red_class))
                },
                t.edited_by
                    .as_deref()
                    .map(|b| format!("  edited by {b}"))
                    .unwrap_or_default()
            ));
        }
        for a in v.open_ambiguities() {
            out.push(look.paint(
                Token::Attention,
                &format!(
                    "            Ambiguous: {} — reading A: given {}, expects {} · reading B: given {}, expects {}",
                    a.scenario, a.a.given, a.a.expect, a.b.given, a.b.expect
                ),
            ));
        }
        for d in &v.discarded {
            out.push(look.paint(
                Token::Muted,
                &format!(
                    "            discarded {} — {}",
                    d.path,
                    d.why.replace('_', " ")
                ),
            ));
        }
        if v.state != S::None || !v.tests.is_empty() {
            let held = match v.held_out.state.as_str() {
                "kept" => format!("Held out: {}", v.held_out.count),
                "off" => "Held out: off".to_owned(),
                _ => "Held out: 0".to_owned(),
            };
            let target = v.strength_target.map_or_else(
                || "Strength target: none set".to_owned(),
                |t| format!("Strength target: {t}%"),
            );
            let covered = v.scenarios.len() - v.uncovered.len().min(v.scenarios.len());
            out.push(look.paint(
                Token::Muted,
                &format!(
                    "            {held} · {target} · {covered} of {} scenarios covered",
                    v.scenarios.len()
                ),
            ));
        } else {
            out.push(look.paint(
                Token::Accent,
                &format!(
                    "            → speccoder review tests {} --write  ({} author call{}{})",
                    v.req,
                    v.calls,
                    if v.calls == 1 { "" } else { "s" },
                    if v.ambiguity_check {
                        ""
                    } else {
                        " · ambiguity check off"
                    }
                ),
            ));
        }
        if let Some(e) = &v.error {
            out.push(look.paint(Token::Attention, &format!("            {e}")));
        }
    }
    out
}

/// `review comments`: the tray, then the last revision turn.
#[must_use]
pub fn comments(
    c: &speccoder_core::oracle::CommentsView,
    look: &crate::style::Look,
) -> Vec<String> {
    use crate::style::Token;
    let mut out = Vec::new();
    for d in &c.drafts {
        out.push(format!(
            "  {:<4} {}  {}{}",
            d.id,
            d.anchor.place(),
            shorten(&d.text, 80),
            if d.state == speccoder_core::oracle::DraftState::Outdated {
                look.paint(Token::Attention, "  outdated")
            } else {
                String::new()
            }
        ));
        out.push(look.paint(
            Token::Muted,
            &format!("       \"{}\"", shorten(d.anchor.quote(), 80)),
        ));
    }
    if let Some(t) = &c.turn {
        out.push(format!(
            "Revision {} ({}): {} section(s) changed{}",
            t.id,
            t.outcome,
            t.changed.len(),
            if t.outside.is_empty() {
                String::new()
            } else {
                format!(", outside your comments: {}", t.outside.join("; "))
            }
        ));
    }
    out
}

/// `attest verify --branch` / `attest badge`: one line per tick, then the
/// message (the title, or the badge).
pub fn branch_verify(
    out: &mut dyn Write,
    report: &speccoder_core::verify_branch::BranchReport,
    message: &str,
) -> std::io::Result<()> {
    use speccoder_core::verify_branch::TickOutcome;
    for r in &report.ticks {
        let what = match (r.outcome, r.verdict.as_deref(), r.reason) {
            (TickOutcome::Evidenced, Some("regression_only"), _) => match &r.regression {
                Some(why) => format!("regression_only — {why}"),
                None => "regression_only".to_owned(),
            },
            (TickOutcome::Evidenced, Some(v), _) => v.to_owned(),
            (TickOutcome::Stale, ..) => "stale".to_owned(),
            (TickOutcome::Regressed, ..) => "regressed".to_owned(),
            (_, _, Some(reason)) => format!("unverifiable: {}", reason.word()),
            _ => "unverifiable".to_owned(),
        };
        let detail = r
            .detail
            .as_deref()
            .map(|d| format!(" — {d}"))
            .unwrap_or_default();
        writeln!(out, "  {}/{}  {what}{detail}", r.tick.feature, r.tick.task)?;
    }
    for n in &report.not_evaluated {
        writeln!(out, "  not evaluated: {n}")?;
    }
    writeln!(out, "{message}")
}

/// An Ask turn: the model's words with its checked sources numbered, a
/// proposal with its command, and how to go on.
pub fn ask(r: &speccoder_core::ask::AskReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::Token;
    let read: Vec<&speccoder_core::ask::Citation> =
        r.citations.iter().filter(|c| c.state == "read").collect();
    let mut answer = r.answer.clone();
    for c in &r.citations {
        let to = match read.iter().position(|x| x.marker == c.marker) {
            Some(i) => look.paint(Token::Accent, &format!("[{}]", i + 1)),
            None => look.paint(Token::Danger, "[?]"),
        };
        answer = answer.replace(&c.marker, &to);
    }
    let mut out = Vec::new();
    if !answer.is_empty() {
        out.push(look.paint(Token::Muted, "The model says:"));
        out.extend(answer.lines().map(|l| format!("  {l}")));
    }
    if read.is_empty() && !answer.is_empty() {
        out.push(look.paint(Token::Muted, "  No sources — the model's words only."));
    }
    if !r.citations.is_empty() {
        out.push(String::new());
        out.push(look.paint(Token::Accent, "Sources"));
        for (i, c) in read.iter().enumerate() {
            out.push(format!("  [{}] {}", i + 1, c.label));
        }
        for c in r.citations.iter().filter(|c| c.state != "read") {
            out.push(look.paint(
                Token::Danger,
                &format!("  [?] {} — not among what was read", c.marker),
            ));
        }
    }
    if let Some(p) = &r.proposal {
        let kind = match p.kind.as_str() {
            "quick_change" => "Quick change",
            "bug_fix" => "Bug fix",
            "nudge" => "Nudge",
            "answer" => "Answer",
            "start_spec" => "Start a spec",
            other => other,
        };
        out.push(String::new());
        out.push(look.paint(
            Token::Attention,
            &format!("Proposal · {kind} — {}", p.title),
        ));
        let f = &p.fields;
        let field = |out: &mut Vec<String>, name: &str, v: &Option<String>| {
            if let Some(v) = v {
                out.push(format!("  {name:<10} {v}"));
            }
        };
        field(&mut out, "task", &f.target);
        field(&mut out, "request", &f.request);
        field(&mut out, "symptom", &f.symptom);
        field(&mut out, "note", &f.note);
        field(&mut out, "answer", &f.answer);
        field(&mut out, "spec", &f.description);
        for (name, list) in [
            ("check", &f.checks),
            ("expected", &f.expected),
            ("unchanged", &f.unchanged),
        ] {
            for v in list {
                out.push(format!("  {name:<10} {v}"));
            }
        }
        match &p.blocked {
            Some(why) => out.push(look.paint(Token::Danger, &format!("  cannot now: {why}"))),
            None => out.push(format!(
                "  {} {}",
                look.paint(Token::Muted, "record it:"),
                look.paint(Token::Accent, &p.command)
            )),
        }
    }
    out.push(String::new());
    out.push(look.paint(
        Token::Muted,
        &format!(
            "{} · turn {} · {} tokens · go on: speccoder ask --continue \"…\"",
            r.conversation,
            r.turn,
            r.usage.billed()
        ),
    ));
    out
}

/// An exploration: the approaches to choose from as numbered cards, what
/// constrains them and what is open — each by its source — then the brief
/// once chosen; or the sessions.
pub fn explore(
    p: &speccoder_core::explore::ExplorePayload,
    look: &crate::style::Look,
) -> Vec<String> {
    use crate::style::Token;
    let mut out = Vec::new();
    if let Some(list) = &p.sessions {
        for e in list {
            let mark = match e.state.as_str() {
                "started" => look.paint(Token::Verified, "started"),
                "chosen" => look.paint(Token::Accent, "chosen"),
                _ => look.paint(Token::Muted, "open"),
            };
            let unit = e
                .unit
                .as_deref()
                .map_or_else(String::new, |u| format!(" → {u}"));
            out.push(format!(
                "  {}  {mark}  {}{unit}",
                look.paint(Token::Muted, &e.id),
                e.idea
            ));
        }
        return out;
    }
    if let Some(s) = &p.session {
        let why = match s.selected_because.as_str() {
            "format" => "the format's own",
            "flag" => "as asked",
            _ => "speccoder's own — the format has none",
        };
        out.push(look.paint(Token::Muted, &format!("{} · {} ({why})", s.id, s.skill)));
    }
    if p.brief.is_none() {
        for (i, a) in p.approaches.iter().enumerate() {
            out.push(String::new());
            out.push(format!(
                "  {} {}",
                look.paint(Token::Accent, &format!("{}.", i + 1)),
                look.paint(Token::Accent, &a.title)
            ));
            out.push(format!("     {}", a.summary));
            for t in &a.tradeoffs {
                out.push(format!("     {} {t}", look.paint(Token::Muted, "gives up")));
            }
            for r in &a.risks {
                out.push(format!("     {} {r}", look.paint(Token::Attention, "risk")));
            }
        }
        for (title, items) in [
            ("Constraints", &p.constraints),
            ("Open questions", &p.open_questions),
        ] {
            if items.is_empty() {
                continue;
            }
            out.push(String::new());
            out.push(look.paint(Token::Muted, title));
            for i in items {
                let from = match i.source.as_str() {
                    "person" => " (you)",
                    "nobody" => " (nobody could answer)",
                    _ => "",
                };
                out.push(format!("  - {}{from}", i.text));
            }
        }
    }
    if let (Some(brief), Some(c)) = (&p.brief, &p.choice) {
        out.push(String::new());
        out.push(look.paint(
            Token::Accent,
            &format!(
                "Brief · approach {} · {}",
                c.approach,
                &c.digest[..c.digest.len().min(12)]
            ),
        ));
        out.extend(brief.lines().skip(1).map(|l| format!("  {l}")));
    }
    out.push(String::new());
    out
}

/// The conversations, newest first.
pub fn ask_conversations(
    r: &speccoder_core::ask::AskConversations,
    look: &crate::style::Look,
) -> Vec<String> {
    use crate::style::Token;
    r.conversations
        .iter()
        .map(|c| {
            let state = if c.open { "" } else { " (ended)" };
            format!(
                "  {}  {}  {}",
                look.paint(Token::Muted, &c.id),
                c.title,
                look.paint(Token::Muted, &format!("{} turns{state}", c.turns))
            )
        })
        .collect()
}

/// What judges a task, in words: `progress on its story's oracle`,
/// `linked US3-1`, `its story's checkpoint`.
fn judged_words(j: &speccoder_core::story::Judged) -> String {
    use speccoder_core::story::Judged;
    match j {
        Judged::Progress => "the scenarios it turns green on its story's oracle".to_owned(),
        Judged::Linked { scenarios } => format!(
            "linked {} — they must be green after it",
            scenarios.join(" ")
        ),
        Judged::Checkpoint => {
            "its story's checkpoint — every scenario must be green after it".to_owned()
        }
    }
}

/// `speccoder hooks`: one line per hook — its trust, what it guards or
/// hears, its digest and its last runs as marks — and the way to trust it.
#[must_use]
pub fn hooks(r: &speccoder_core::hooks::HooksReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::Token;
    use speccoder_core::hooks::TrustState;
    let mut out = Vec::new();
    if let Some(p) = &r.problem {
        out.push(look.paint(Token::Danger, p));
        return out;
    }
    // A test's verdict is the message: the list would only repeat it.
    if r.tested.is_some() {
        return out;
    }
    if r.hooks.is_empty() {
        out.push("A gate the tick waits for, and an observer that hears it:".to_owned());
        out.push(String::new());
        for line in STARTERS.lines() {
            out.push(if line.is_empty() {
                String::new()
            } else {
                format!("  {line}")
            });
        }
        return out;
    }
    let width = r.hooks.iter().map(|h| h.name.len()).max().unwrap_or(0);
    let listens = r.hooks.iter().map(|h| h.listens.len()).max().unwrap_or(0);
    for h in &r.hooks {
        let (mark, token) = match h.state {
            TrustState::Trusted => ("●", Token::Verified),
            TrustState::Untrusted => ("○", Token::Attention),
            TrustState::Changed => ("◐", Token::Attention),
        };
        let marks: String = h
            .recent
            .iter()
            .rev()
            .take(8)
            .rev()
            .map(|run| match run.outcome.as_str() {
                "passed" | "delivered" => '✓',
                "not_run" | "skipped_untrusted" => '–',
                _ => '✗',
            })
            .collect();
        let tail = match h.state {
            TrustState::Trusted => {
                let short: String = h
                    .digest
                    .trim_start_matches("sha256:")
                    .chars()
                    .take(12)
                    .collect();
                let last = h
                    .recent
                    .last()
                    .and_then(|run| {
                        run.error
                            .as_ref()
                            .map(|e| format!("  last: {} — {e}", run.outcome))
                    })
                    .unwrap_or_default();
                format!("{short}  {marks}{last}")
            }
            s => s.as_str().to_owned(),
        };
        let line = format!(
            "  {} {:width$}  {:listens$}  {}",
            look.paint(token, mark),
            h.name,
            h.listens,
            look.paint(Token::Muted, tail.trim_end()),
        );
        out.push(line.trim_end().to_owned());
        if h.state != TrustState::Trusted {
            out.push(format!("      trust it: speccoder hooks trust {}", h.name));
            out.push(format!("      in CI:    {}", h.trust_flag));
        }
        if let Some(p) = &h.problem {
            out.push(format!("      {}", look.paint(Token::Danger, p)));
        }
    }
    out
}

/// Two hooks to copy: a gate and an observer.
pub const STARTERS: &str = "[hooks.licence]\nat = \"tick\"                    # before a tick; \"pr\": before a pull request\nargv = [\"cargo\", \"deny\", \"check\", \"licenses\"]   # only exit 0 lets it through\nnetwork = true\n\n[hooks.team-chat]\non = [\"task.ticked\", \"task.stopped\"]\nurl = \"https://hooks.example.com/speccoder\"   # a signed CloudEvent; data.summary is one sentence\nsecret_env = \"SPECCODER_HOOK_SECRET\"";

/// What a person sees before trusting a hook: its definition, every file it
/// runs with its digest, programs outside the repository, and for a
/// changed hook what it was.
#[must_use]
pub fn trust_prompt(e: &speccoder_core::hooks::HookEntry) -> Vec<String> {
    let mut out = vec![format!(
        "{} — {} that {}",
        e.name,
        if e.role == "gate" {
            "a gate"
        } else {
            "an observer"
        },
        if e.role == "gate" {
            format!("stands {}", e.listens)
        } else {
            e.listens.clone()
        }
    )];
    out.push(String::new());
    if let Some(before) = &e.trusted_definition {
        out.push("It changed. Trusted before:".to_owned());
        out.extend(before.lines().map(|l| format!("  - {l}")));
        out.push("Now:".to_owned());
        out.extend(e.definition.lines().map(|l| format!("  + {l}")));
    } else {
        out.extend(e.definition.lines().map(|l| format!("  {l}")));
    }
    for f in &e.files {
        out.push(format!("  runs {}  {}", f.path, f.digest));
    }
    for p in &e.outside {
        out.push(format!(
            "  runs {p}  (outside the repository: not digested)"
        ));
    }
    out.push(format!("  digest {}", e.digest));
    out.push(String::new());
    out
}

/// `speccoder extensions`: each extension, its trust, and what it
/// contributes in words; none: how to add one.
pub fn extensions(
    r: &speccoder_core::extensions::ExtensionsReport,
    look: &crate::style::Look,
) -> Vec<String> {
    use crate::style::Token;
    use speccoder_core::hooks::TrustState;
    let mut out = Vec::new();
    if r.extensions.is_empty() {
        out.push("An extension is a folder: gates, views, skills and MCP servers, trusted by one digest.".to_owned());
        out.push("  speccoder extensions add ./path/to/folder".to_owned());
        out.push("  speccoder extensions add https://github.com/you/ext@<commit>".to_owned());
        return out;
    }
    for e in &r.extensions {
        let (mark, token, state) = if !e.problems.is_empty() {
            ("✗", Token::Danger, "cannot be loaded")
        } else {
            match e.trust {
                TrustState::Trusted => ("●", Token::Verified, "trusted"),
                TrustState::Untrusted => ("○", Token::Attention, "waits for your trust"),
                TrustState::Changed => ("◐", Token::Attention, "changed since you trusted it"),
            }
        };
        let version = e
            .version
            .as_deref()
            .map(|v| format!(" {v}"))
            .unwrap_or_default();
        let source = match e.source {
            speccoder_core::extensions::ExtensionSource::AgentPlugins => "",
            speccoder_core::extensions::ExtensionSource::SpecKit => " (Spec Kit)",
        };
        out.push(format!(
            "  {} {}{version}{source}  {}",
            look.paint(token, mark),
            e.name,
            look.paint(Token::Muted, state)
        ));
        for p in &e.problems {
            out.push(format!("      {}", look.paint(Token::Danger, p)));
        }
        if let Some(c) = &e.changes {
            for w in &c.widened {
                out.push(format!(
                    "      {} {w}",
                    look.paint(Token::Attention, "widened:")
                ));
            }
        }
        for c in &e.contributions {
            out.push(format!("      {}", c.line));
        }
        if e.problems.is_empty() && e.trust != TrustState::Trusted {
            out.push(format!(
                "      trust it: speccoder extensions trust {}",
                e.name
            ));
            out.push(format!("      in CI:    {}", e.trust_flag));
        }
    }
    out
}

/// What a person sees before trusting an extension: what changed (widened
/// first), what it contributes and reaches, its files and the digest.
#[must_use]
pub fn extension_trust_prompt(e: &speccoder_core::extensions::Extension) -> Vec<String> {
    let mut out = vec![format!(
        "{}{} — {}",
        e.name,
        e.version
            .as_deref()
            .map(|v| format!(" {v}"))
            .unwrap_or_default(),
        e.description.as_deref().unwrap_or("an extension")
    )];
    out.push(String::new());
    if let Some(c) = &e.changes {
        out.push("It changed since you trusted it.".to_owned());
        for w in &c.widened {
            out.push(format!("  ! {w}"));
        }
        for g in &c.gone {
            out.push(format!("  - {g}"));
        }
        for f in &c.files {
            out.push(format!("  changed {f}"));
        }
        out.push(String::new());
    }
    out.push("It contributes:".to_owned());
    for c in &e.contributions {
        out.push(format!("  {}", c.line));
    }
    out.push(String::new());
    out.push(format!("  {} files in {}", e.files.len(), e.folder));
    if let Some(o) = &e.origin {
        out.push(format!(
            "  its source.toml says: from {}{}",
            o.url,
            o.commit
                .as_deref()
                .map(|c| format!(" at {c}"))
                .unwrap_or_default()
        ));
    }
    out.push(format!("  digest {}", e.digest));
    out.push(String::new());
    out
}

/// An attempt's thread as lines: the model's words indented and quoted
/// (claims), each call one line, the evidence as rules.
#[must_use]
pub fn thread(t: &speccoder_core::thread::Thread) -> Vec<String> {
    use speccoder_core::thread::{Row, RowKind};
    fn call(r: &Row) -> String {
        let mark = match r.outcome.as_deref() {
            Some("failed") => "✗",
            Some("refused") => "⊘",
            Some("waiting") => "…",
            _ => "✓",
        };
        let mut s = format!(
            "{mark} {} {}",
            r.verb.as_deref().unwrap_or("Called"),
            r.object.as_deref().unwrap_or_default()
        );
        if let (Some(a), Some(d)) = (r.added, r.removed) {
            s.push_str(&format!(" +{a} −{d}"));
        }
        if r.outcome.as_deref() == Some("waiting") {
            s.push_str("  waits for you");
        }
        if let Some(d) = r.decided.as_deref() {
            s.push_str("  ");
            s.push_str(if d == "you" { "you approved" } else { d });
        }
        s
    }
    let mut out = Vec::new();
    if t.more > 0 {
        out.push(format!("  … {} earlier", t.more));
    }
    for r in &t.rows {
        match r.kind {
            RowKind::Thought => out.push(format!(
                "  ∴ {}",
                r.conclusion
                    .as_deref()
                    .unwrap_or(&r.text)
                    .replace('\n', " ")
            )),
            RowKind::Words => out.push(format!("  “{}”", r.text.replace('\n', " "))),
            RowKind::Call | RowKind::Approval => out.push(format!("  {}", call(r))),
            RowKind::Fold => out.push(format!("  ▸ {}", r.text)),
            RowKind::Divider => out.push(format!("  ━━ {}", r.text)),
        }
    }
    out
}

/// A waiting call's facts, as lines: what it is and can reach, why it asks,
/// where its arguments came from — then the model's words, marked as its.
#[must_use]
pub fn explanation(x: &speccoder_core::thread::Explanation) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(p) = &x.program {
        out.push(match &x.path {
            Some(path) if path != p => format!("program   {p} ({path})"),
            _ => format!("program   {p}"),
        });
    }
    if !x.hosts.is_empty() {
        out.push(format!("reaches   {}", x.hosts.join(", ")));
    }
    if !x.outside.is_empty() {
        out.push(format!("outside   {}", x.outside.join(", ")));
    }
    if !x.reach.is_empty() {
        out.push(format!("sandbox   {}", x.reach));
    }
    out.push(format!("asks      because {}", x.rule));
    for p in &x.provenance {
        out.push(format!("from      {p}"));
    }
    if !x.task.is_empty() {
        out.push(
            format!("task      {} {}", x.task, x.title)
                .trim_end()
                .to_owned(),
        );
    }
    for s in &x.scenarios {
        out.push(format!("checks    {s}"));
    }
    if let Some(s) = &x.said {
        out.push(format!("the model said: “{s}” (its claim)"));
    }
    if let Some(r) = &x.reasoning {
        out.push(format!("the model thought: {r} (its claim)"));
    }
    out
}

/// ✓ passed, ✗ blocked, – not run.
const fn gate_mark(state: speccoder_core::hooks::GateState) -> &'static str {
    match state {
        speccoder_core::hooks::GateState::Passed => "✓",
        speccoder_core::hooks::GateState::Blocked => "✗",
        speccoder_core::hooks::GateState::NotRun => "–",
    }
}

/// `speccoder projects`: each project under its state, with what waits.
#[must_use]
pub fn projects(r: &speccoder_core::projects::ProjectsReport) -> Vec<String> {
    use speccoder_core::projects::ProjectState as S;
    let word = |s: S| match s {
        S::BlockedOnYou => "Blocked on you",
        S::Working => "Working",
        S::CantTell => "Can't tell — may need you",
        S::ReadyToReview => "Ready to review",
        S::Idle => "Idle",
        S::Missing => "Gone",
    };
    let mut out = Vec::new();
    if r.projects.is_empty() {
        out.push("No projects yet: open one with `speccoder ui` in its folder.".to_owned());
        return out;
    }
    let mut last = None;
    for p in &r.projects {
        if last != Some(p.state) {
            out.push(word(p.state).to_owned());
            last = Some(p.state);
        }
        let mut line = format!(
            "  {}{}  {}",
            p.name,
            if p.current { " (here)" } else { "" },
            p.shown
        );
        match (p.waiting, &p.unknown) {
            _ if p.state == S::Missing => line.push_str(&format!(
                "  {} — `speccoder projects forget {}`",
                p.unknown.as_deref().unwrap_or("gone"),
                p.name
            )),
            (Some(n), _) if n > 0 => line.push_str(&format!("  {n} waiting")),
            (None, Some(why)) => line.push_str(&format!("  ? waiting — {why}")),
            _ => {}
        }
        if let Some(l) = &p.live {
            line.push_str(&format!(
                "  {}{}",
                l.task,
                l.stage
                    .as_ref()
                    .map(|s| format!(" · {s}"))
                    .unwrap_or_default()
            ));
        }
        if let Some(e) = &p.elsewhere {
            line.push_str(&format!("  open in process {}", e.pid));
        }
        out.push(line);
    }
    let blocked: Vec<_> = r
        .items
        .iter()
        .filter(|i| i.group == "blocked_on_you")
        .collect();
    if !blocked.is_empty() {
        out.push(String::new());
        out.push("Waiting for you".to_owned());
        for i in blocked {
            out.push(format!(
                "  {} · {}{} · {}",
                i.project,
                i.feature,
                i.task
                    .as_ref()
                    .map(|t| format!(" · {t}"))
                    .unwrap_or_default(),
                i.title
            ));
        }
    }
    out
}

/// `speccoder trust`: each agent file with where it stands and who reads it.
#[must_use]
pub fn trust(r: &speccoder_core::agent_files::TrustReport) -> Vec<String> {
    let width = r.files.iter().map(|f| f.path.len()).max().unwrap_or(0);
    r.files
        .iter()
        .map(|f| {
            let readers: Vec<&str> = f.readers.iter().map(|x| x.as_str()).collect();
            format!(
                "  {:<8} {:<width$}  {} · {}",
                f.state.word(),
                f.path,
                f.kind.word(),
                readers.join(", ")
            )
        })
        .collect()
}

/// `speccoder feedback`: each upstream's items with where they stand, then
/// what other projects ask of this one.
#[must_use]
pub fn feedback(r: &speccoder_core::feedback::FeedbackReport) -> Vec<String> {
    use speccoder_runtime::service::feedback::word;
    let mut out = Vec::new();
    if r.upstreams.is_empty() && r.requests.is_empty() {
        out.push("No upstreams declared: add [upstream.<name>] with `path` or `repo` to speccoder.toml; your agent reports through `speccoder mcp`.".to_owned());
        return out;
    }
    for u in &r.upstreams {
        let to = u.path.as_deref().or(u.repo.as_deref()).unwrap_or_default();
        out.push(format!("Asked of {} ({to}) — {}", u.name, u.outbox));
        if u.items.is_empty() {
            out.push(format!(
                "  nothing open{}",
                if u.exists { "" } else { " (no outbox yet)" }
            ));
        }
        for i in &u.items {
            // Only on GitHub: nothing reads the outbox until it is filed.
            let status = match (&i.status, &u.path) {
                (speccoder_core::feedback::Status::NotSeen, None) => {
                    "not filed yet — Open on GitHub in the app".to_owned()
                }
                (s, _) => word(s),
            };
            out.push(format!(
                "  {} {}  {}{}",
                i.item.id,
                i.item.title,
                status,
                if i.changed { "  (changed since)" } else { "" }
            ));
            if let Some(t) = &i.thread {
                out.push(feedback_hint(t, "source"));
            }
        }
    }
    if !r.requests.is_empty() {
        out.push("Asked of this project".to_owned());
        for q in &r.requests {
            out.push(format!(
                "  {} · {} {}  {}",
                q.source,
                q.item.id,
                q.item.title,
                word(&q.status)
            ));
            if let Some(t) = &q.thread {
                out.push(feedback_hint(t, "target"));
            }
        }
    }
    out
}

/// A feedback thread, including which project owes an answer.
#[must_use]
pub fn feedback_thread(t: &speccoder_core::feedback::FeedbackThread) -> Vec<String> {
    use speccoder_core::feedback::MessageKind;
    let project = |role: &str| {
        if role == "source" {
            &t.source
        } else {
            &t.target
        }
    };
    let mut lines = vec![format!(
        "{} · {:?}  |  {:?} → {:?}",
        t.request.id, t.request.title, t.source, t.target
    )];
    lines.push(format!("Request: {:?}", t.request.text));
    lines.push(speccoder_runtime::service::feedback::word(&t.status));
    if let Some(problem) = &t.summary.problem {
        lines.push(format!("Peer status: {problem:?}"));
    }
    if !t.summary.peer_available {
        let age = t.summary.last_observed_at.map_or_else(
            || "never observed".to_owned(),
            |stamp| format!("last observed at Unix time {stamp}"),
        );
        lines.push(format!("Peer unavailable ({age})"));
    }
    for message in &t.messages {
        let kind = match message.kind {
            MessageKind::Question => "asked",
            MessageKind::Answer => "answered",
        };
        let parent = message
            .parent
            .as_deref()
            .map_or_else(String::new, |p| format!(" in reply to {p}"));
        let previous = if message.revision == t.summary.revision {
            ""
        } else {
            " (earlier request text)"
        };
        lines.push(format!(
            "{} · {:?} {kind}{parent}{previous}: {:?}",
            message.id,
            project(&message.author),
            message.text
        ));
    }
    for receipt in &t.rechecks {
        lines.extend(recheck_receipt(receipt));
    }
    for role in &t.summary.pending_for {
        lines.push(format!("Waiting for {:?}", project(role)));
    }
    if let Some(cursor) = &t.next_cursor {
        lines.push(format!(
            "More: speccoder feedback --thread {} --cursor {cursor}",
            t.summary.handle
        ));
    }
    lines
}

fn recheck_receipt(r: &speccoder_core::feedback::RecheckReceipt) -> Vec<String> {
    use speccoder_core::feedback::{RecheckObservation, RecheckVerdict};
    let verdict = match r.verdict {
        RecheckVerdict::Confirmed => "confirmed for this assertion",
        RecheckVerdict::StillFailing => "still failing",
        RecheckVerdict::Inconclusive => "inconclusive",
    };
    let mut lines = vec![
        format!(
            "Consumer engine: {verdict} · {} · {:?} at {}",
            r.scenario, r.assertion, r.source_commit
        ),
        format!("Dependency: {} → {}", r.baseline_commit, r.candidate),
        format!("Evidence key: {}", r.input_key),
    ];
    for (i, outcome) in r.observations.iter().enumerate() {
        let arm = if i < 2 { "baseline" } else { "candidate" };
        let observed = match outcome {
            RecheckObservation::Passed => "passed",
            RecheckObservation::AssertionFailed => "assertion failed",
            RecheckObservation::Inconclusive => "inconclusive",
        };
        lines.push(format!("  {arm} {}: {observed}", i % 2 + 1));
    }
    if let Some(reason) = &r.reason {
        lines.push(format!("Reason: {reason:?}"));
    }
    lines
}

/// The consumer's explicit comparison preview and any completed receipt.
#[must_use]
pub fn feedback_recheck(v: &speccoder_core::feedback::RecheckView) -> Vec<String> {
    use speccoder_core::feedback::{RecheckState, RecheckVerdict};
    let mut lines = vec![
        format!(
            "{} · {} · {} · {:?}",
            v.unit, v.task, v.scenario, v.assertion
        ),
        format!("Consumer: {}", v.source_commit),
        format!("Dependency: {} → {}", v.baseline_commit, v.candidate),
        format!(
            "Budget: up to {} runs in {} seconds total",
            v.max_runs, v.max_seconds
        ),
        format!("Preview input key: {}", v.input_key),
    ];
    if let Some(dir) = &v.evidence_dir {
        lines.push(format!("Local logs: {dir:?}"));
    }
    match v.state {
        RecheckState::Ready => lines.push(format!(
            "To run, repeat this command with --run {}",
            v.input_key
        )),
        RecheckState::Running => {
            lines.push("Comparison in progress. Preview again for its result.".into())
        }
        RecheckState::Interrupted => lines.push(format!(
            "Previous comparison interrupted. To retry, add --retry {}",
            v.input_key
        )),
        RecheckState::Completed => {}
    }
    if let Some(receipt) = &v.receipt {
        lines.extend(recheck_receipt(receipt));
        if receipt.verdict == RecheckVerdict::Confirmed {
            if v.adoption.as_ref() == Some(&v.candidate) {
                lines.push(format!(
                    "Candidate adopted. Continue with speccoder run --feature {} --task {}",
                    v.unit, v.task
                ));
            } else {
                lines.push(
                    "Adopt the candidate locally, then preview again before running the task."
                        .into(),
                );
            }
        }
    }
    lines
}

fn feedback_hint(t: &speccoder_core::feedback::ThreadSummary, role: &str) -> String {
    let waiting = if t.pending_for.iter().any(|side| side == role) {
        "reply requested · "
    } else {
        ""
    };
    let problem = t
        .problem
        .as_ref()
        .map(|p| format!("{p:?} · "))
        .unwrap_or_default();
    format!(
        "    {waiting}{problem}speccoder feedback --thread {}",
        t.handle
    )
}

/// The editors: the found ones with their launcher, then the rest.
#[must_use]
pub fn editors(r: &speccoder_core::editor::EditorsReport) -> Vec<String> {
    let mine = r.chosen.as_deref().or(r.detected.as_deref());
    r.editors
        .iter()
        .filter(|e| e.found.is_some() || mine == Some(e.id.as_str()))
        .map(|e| {
            format!(
                "  {} {:<14} {}{}",
                if mine == Some(e.id.as_str()) {
                    "●"
                } else {
                    " "
                },
                e.id,
                e.name,
                e.found
                    .as_deref()
                    .map_or_else(|| " (not found)".to_owned(), |f| format!("  {f}"))
            )
        })
        .collect()
}

/// `speccoder done`: one row per line, its findings and fixes under it.
#[must_use]
pub fn done(r: &speccoder_core::done::DoneReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::{Glyph, Token};
    use speccoder_core::done::DoneState;
    let mut out = vec![match &r.base {
        Some(b) => format!("Definition of done (since {b})"),
        None => "Definition of done".to_owned(),
    }];
    for l in &r.lines {
        let glyph = match l.state {
            DoneState::Done => Glyph::Verified,
            DoneState::NotDone => Glyph::Failed,
            DoneState::CantTell => Glyph::TickMissing,
        };
        out.push(format!(
            "  {} {:<12} {}",
            look.cell(glyph),
            l.part.title(),
            l.summary
        ));
        for f in &l.findings {
            let at = f
                .line
                .map_or_else(|| f.path.clone(), |n| format!("{}:{n}", f.path));
            out.push(look.paint(Token::Muted, &format!("      {at}  {}", f.what)));
        }
        if l.more > 0 {
            out.push(format!("      {} more", l.more));
        }
        if l.state != DoneState::Done {
            for fix in &l.fixes {
                out.push(format!("      → {fix}"));
            }
        }
    }
    out
}

/// How long ago, in one short word: `now`, `5m`, `3h`, `2d`.
fn ago(then: u64, now: u64) -> String {
    let s = now.saturating_sub(then);
    match s {
        0..60 => "now".to_owned(),
        60..3600 => format!("{}m ago", s / 60),
        3600..86_400 => format!("{}h ago", s / 3600),
        _ => format!("{}d ago", s / 86_400),
    }
}

/// `claim`: the feature's claims, one line each — whose, since when,
/// until when — then the notices.
#[must_use]
pub fn claims(r: &speccoder_core::claims::ClaimsReport, look: &crate::style::Look) -> Vec<String> {
    use crate::style::{Glyph, Token};
    use speccoder_core::claims::{ClaimState, relative};
    let place = match (&r.remote, r.live) {
        (Some(remote), true) => format!("on {remote}"),
        (Some(remote), false) => format!("on {remote}, as last fetched"),
        (None, _) => "on this machine".to_owned(),
    };
    let mut out = vec![format!("Claims on {} ({place})", r.feature)];
    let who = |v: &speccoder_core::claims::ClaimView| match (&v.claim, v.state) {
        (_, ClaimState::Mine) => "you".to_owned(),
        (Some(c), _) => c.holder.clone(),
        (None, _) => "?".to_owned(),
    };
    let story_w = r.claims.iter().map(|v| v.story.len()).max().unwrap_or(0);
    let who_w = r
        .claims
        .iter()
        .map(|v| who(v).chars().count())
        .max()
        .unwrap_or(0);
    for v in &r.claims {
        let (glyph, what) = match (&v.claim, v.state) {
            (None, _) | (_, ClaimState::Unreadable) => (
                Glyph::Skipped,
                "not a claim speccoder can read — anyone may take it".to_owned(),
            ),
            (Some(c), ClaimState::Done | ClaimState::Mine) if c.done.is_some() => (
                Glyph::Verified,
                format!("done on {}, held until it is merged", c.branch),
            ),
            (Some(c), ClaimState::Stale) => (
                Glyph::Skipped,
                format!("ran out {} — anyone may take it", relative(c.until, r.at)),
            ),
            (Some(c), state) => (
                if state == ClaimState::Mine {
                    Glyph::Running
                } else {
                    Glyph::Attention
                },
                format!(
                    "since {} · until {}",
                    relative(c.since, r.at),
                    relative(c.until, r.at)
                ),
            ),
        };
        out.push(format!(
            "  {} {:<story_w$}  {:<who_w$}  {}",
            look.cell(glyph),
            v.story,
            who(v),
            look.paint(Token::Muted, &what),
        ));
    }
    for n in &r.notices {
        out.push(look.paint(Token::Muted, &format!("  {n}")));
    }
    out
}

/// `speccoder forecast`: one line per sibling, problems first.
pub fn forecast(
    r: &speccoder_core::forecast::ForecastReport,
    look: &crate::style::Look,
    now: u64,
) -> Vec<String> {
    use crate::style::{Glyph, Token};
    use speccoder_core::forecast::{FetchState, PairVerdict};
    let fetched = match &r.fetch {
        FetchState::Fetched => ", fetched".to_owned(),
        FetchState::Skipped => ", as last fetched".to_owned(),
        FetchState::NoRemote => String::new(),
        FetchState::Failed { why } => format!(", not fetched: {why}"),
    };
    let n = r.pairs.len();
    let mut out = vec![format!(
        "Merge forecast for {} ({n} {}{fetched})",
        r.branch,
        if n == 1 { "branch" } else { "branches" }
    )];
    if r.oracle.tests > 0 {
        out.push(look.paint(
            Token::Muted,
            &format!(
                "  your oracle: {} of {} scenarios pass on your branch",
                r.oracle.green, r.oracle.scenarios
            ),
        ));
    }
    let width = r
        .pairs
        .iter()
        .map(|p| p.branch.chars().count())
        .max()
        .unwrap_or(0);
    let who_of = |p: &speccoder_core::forecast::PairForecast| {
        let at = ago(p.updated, now);
        if p.author.is_empty() {
            at
        } else {
            format!("{} · {at}", p.author)
        }
    };
    let who_width = r
        .pairs
        .iter()
        .map(|p| who_of(p).chars().count())
        .max()
        .unwrap_or(0);
    for p in &r.pairs {
        let (glyph, what) = match p.verdict {
            PairVerdict::Conflicts => (
                Glyph::Failed,
                format!("conflicts in {}", p.files.join(", ")),
            ),
            PairVerdict::Breaks => {
                let mut parts: Vec<String> = p
                    .broken
                    .iter()
                    .map(|b| {
                        let whose = if b.mine {
                            String::new()
                        } else {
                            format!("{}'s ", b.unit)
                        };
                        match &b.contract {
                            Some(c) => format!("breaks {whose}{} ({c})", b.scenario),
                            None => format!("breaks {whose}{}", b.scenario),
                        }
                    })
                    .collect();
                if !p.rewritten.is_empty() {
                    parts.push(format!("rewrites oracle tests {}", p.rewritten.join(", ")));
                }
                (Glyph::Failed, parts.join("; "))
            }
            PairVerdict::NotJudged => (
                Glyph::Ready,
                format!("not judged — {}", p.why.as_deref().unwrap_or("no reason")),
            ),
            PairVerdict::NoConflictObserved => (
                Glyph::Verified,
                format!(
                    "no conflict observed ({} {} held)",
                    p.held,
                    if p.held == 1 { "scenario" } else { "scenarios" }
                ),
            ),
        };
        let who = format!("{:<who_width$}", who_of(p));
        out.push(format!(
            "  {} {:<width$}  {}  {what}",
            look.cell(glyph),
            p.branch,
            look.paint(Token::Muted, &who),
        ));
        for b in &p.broken {
            out.push(look.paint(
                Token::Muted,
                &format!(
                    "      {} fails on the merge, passes on its own branch",
                    b.test
                ),
            ));
        }
        if let Some(why) = &p.setup {
            out.push(look.paint(
                Token::Muted,
                &format!("      {}", why.lines().last().unwrap_or(why)),
            ));
        }
        if !p.flaky.is_empty() {
            out.push(look.paint(
                Token::Muted,
                &format!("      flaky, not counted: {}", p.flaky.join(", ")),
            ));
        }
    }
    if !r.unchecked.is_empty() {
        out.push(format!(
            "  {} older {} not checked: name {} to check {}",
            r.unchecked.len(),
            if r.unchecked.len() == 1 {
                "branch"
            } else {
                "branches"
            },
            if r.unchecked.len() == 1 { "it" } else { "them" },
            if r.unchecked.len() == 1 { "it" } else { "them" },
        ));
    }
    for n in &r.notices {
        out.push(format!("  ! {n}"));
    }
    if r.ran + r.reused > 0 {
        out.push(look.paint(
            Token::Muted,
            &format!("  {} test runs, {} reused", r.ran, r.reused),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use speccoder_core::verify::Denials;

    #[test]
    fn a_failed_check_shows_five_denials_and_counts_the_rest() {
        let d = Denials {
            denied: (0..10)
                .map(|i| format!("sh: file-write-create /etc/{i} — x"))
                .collect(),
            more: 490,
            note: Some("the record may be incomplete (the host was busy)".into()),
        };
        let lines = sandbox_lines(&d);
        assert_eq!(lines.len(), 7, "{lines:#?}");
        assert_eq!(lines[0], "sandbox denied: sh: file-write-create /etc/0 — x");
        assert_eq!(lines[5], "… and 495 more");
        assert!(lines[6].contains("incomplete"));
        let note_only = Denials {
            note: Some("only refused system calls are reported on Linux".into()),
            ..Denials::default()
        };
        assert!(sandbox_lines(&note_only).is_empty());
    }
}
