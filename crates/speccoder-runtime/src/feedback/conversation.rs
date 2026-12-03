//! Local participants own their outgoing messages. The reporting project
//! publishes the routing record before it publishes the matching Markdown marker.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use speccoder_core::feedback::{
    FeedbackThread, Item, Message, MessageKind, Status, ThreadSummary, bind_item, parse_outbox,
};

use super::{Declared, canonical, clean, now, outbox_file, upstreams};
use crate::integrity::sha256_hex;

const PAGE: usize = 50;
const LIMIT: usize = 4096;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Stored {
    message: Message,
    input_digest: String,
}

#[derive(Serialize, Deserialize)]
struct Binding {
    handle: String,
    source: String,
    target: String,
    source_store: String,
    target_store: String,
    upstream: String,
    outbox: String,
    original: Item,
    revision: String,
    created: u64,
    inherited: Option<super::Decision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<super::recheck_runner::Origin>,
}

/// Input to one end of a project conversation. The host resolves the author.
pub struct ReplyInput<'a> {
    /// Revision seen by the sender.
    pub revision: &'a str,
    /// Question or answer.
    pub kind: MessageKind,
    /// Question receipt for an answer.
    pub parent: Option<&'a str>,
    /// Sender-generated retry key.
    pub operation_id: &'a str,
    /// Body before masking.
    pub text: &'a str,
}

fn io_err(e: std::io::Error) -> String {
    format!("feedback storage: {e}")
}

pub(super) fn publish(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or("missing feedback directory")?;
    fs::create_dir_all(dir).map_err(io_err)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(io_err)?;
    if let Ok(meta) = path.metadata() {
        tmp.as_file()
            .set_permissions(meta.permissions())
            .map_err(io_err)?;
    }
    tmp.write_all(bytes).map_err(io_err)?;
    tmp.as_file().sync_all().map_err(io_err)?;
    tmp.persist(path).map_err(|e| io_err(e.error))?;
    File::open(dir).and_then(|f| f.sync_all()).map_err(io_err)
}

fn lock_file(path: &Path, shared: bool) -> Result<File, String> {
    let dir = path.parent().ok_or("missing feedback lock directory")?;
    fs::create_dir_all(dir).map_err(io_err)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(io_err)?;
    if shared {
        file.lock_shared()
    } else {
        file.lock()
    }
    .map_err(io_err)?;
    Ok(file)
}

fn store_id(state: &Path, root: &Path) -> String {
    crate::worktree::project_state_dir(state, root)
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn lock_path(state: &Path, root: &Path) -> PathBuf {
    state.join("feedback-locks").join(store_id(state, root))
}

pub(super) fn lock_project(state: &Path, root: &Path) -> Result<File, String> {
    lock_file(&lock_path(state, root), false)
}

// A pair of atomic files still needs a consistent read: reading the two
// sides either side of a concurrent question and answer can yield an
// orphan answer. The same lock order covers readers and writers.
fn lock_edge(state: &Path, b: &Binding, shared: bool) -> Result<Vec<File>, String> {
    [&b.source_store, &b.target_store]
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|id| lock_file(&state.join("feedback-locks").join(id), shared))
        .collect()
}

fn source_id(source: &Path) -> String {
    sha256_hex(canonical(source).as_bytes())
}

fn directory(state: &Path) -> PathBuf {
    state.join("feedback-sources")
}

pub(super) fn sources(state: &Path) -> BTreeMap<PathBuf, String> {
    let mut paths: BTreeMap<_, _> = crate::welcome::recent(state)
        .into_iter()
        .map(|r| (PathBuf::from(r.path), r.name))
        .collect();
    if let Ok(entries) = fs::read_dir(directory(state)) {
        for entry in entries.flatten() {
            if let Ok(s) = fs::read_to_string(entry.path().join("source")) {
                let p = PathBuf::from(&s);
                if source_id(&p) == entry.file_name().to_string_lossy() {
                    let name = p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    paths.entry(p).or_insert(name);
                }
            }
        }
    }
    paths
}

fn valid_handle(handle: &str) -> bool {
    handle.len() == 96
        && handle
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn revision(i: &Item) -> String {
    let mut frame = Vec::new();
    for field in [i.title.as_bytes(), i.text.as_bytes()] {
        frame.extend_from_slice(&(field.len() as u64).to_be_bytes());
        frame.extend_from_slice(field);
    }
    sha256_hex(&frame)
}

pub(super) fn decision_key(source: &Path, item: &Item) -> String {
    match &item.incarnation {
        Some(h) => format!("{}#{}@{h}", canonical(source), item.id),
        None => super::key(source, &item.id),
    }
}

pub(super) fn decision(
    state: &Path,
    source: &Path,
    item: &Item,
    ledger: &super::Ledger,
) -> Option<super::Decision> {
    ledger
        .decisions
        .get(&decision_key(source, item))
        .cloned()
        .or_else(|| {
            let handle = item.incarnation.as_ref()?;
            let (b, _) = route(state, source, handle).ok()?;
            (b.source == canonical(source) && b.original.id == item.id)
                .then_some(b.inherited)
                .flatten()
        })
}

fn binding_path(state: &Path, handle: &str) -> Result<PathBuf, String> {
    if !valid_handle(handle) {
        return Err("invalid feedback thread handle".into());
    }
    Ok(directory(state)
        .join(&handle[..64])
        .join(format!("{handle}.json")))
}

fn route(state: &Path, root: &Path, handle: &str) -> Result<(Binding, &'static str), String> {
    let file = binding_path(state, handle)?;
    let bytes = fs::read(file).map_err(|e| format!("unknown or unreadable thread: {e}"))?;
    let b: Binding =
        serde_json::from_slice(&bytes).map_err(|e| format!("unreadable thread: {e}"))?;
    let valid_store = |s: &str| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit());
    if !valid_store(&b.source_store)
        || !valid_store(&b.target_store)
        || b.handle != handle
        || sha256_hex(b.source.as_bytes()) != handle[..64]
        || b.source == b.target
    {
        return Err("invalid feedback routing record".into());
    }
    let here = canonical(root);
    let role = if here == b.source {
        "source"
    } else if here == b.target {
        "target"
    } else {
        return Err("this project is outside this feedback thread".into());
    };
    Ok((b, role))
}

pub(super) fn mark(
    state: &Path,
    root: &Path,
    up: &Declared,
    current: &str,
    id: &str,
    inherit: bool,
    origin: Option<super::recheck_runner::Origin>,
) -> Result<String, String> {
    let target = up
        .path
        .as_ref()
        .filter(|p| p.is_dir())
        .ok_or("upstream is unavailable")?;
    let source = canonical(root);
    let target = canonical(target);
    if source == target {
        return Err("a conversation needs two distinct projects".into());
    }
    let mut entropy = [0u8; 16];
    File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut entropy))
        .map_err(io_err)?;
    let nonce = entropy
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let handle = format!("{}{nonce}", source_id(root));
    let out = bind_item(current, id, &handle).ok_or("item missing or already marked")?;
    let item = parse_outbox(current)
        .into_iter()
        .find(|i| i.id == id)
        .ok_or("item missing")?;
    let inherited = if inherit {
        super::load(state, Path::new(&target))?
            .decisions
            .get(&super::key(root, id))
            .cloned()
    } else {
        None
    };
    let b = Binding {
        origin,
        inherited,
        source: source.clone(),
        source_store: store_id(state, root),
        target_store: store_id(state, Path::new(&target)),
        target,
        upstream: up.name.clone(),
        outbox: up.outbox.clone(),
        revision: revision(&item),
        original: clean(item),
        created: now(),
        handle: handle.clone(),
    };
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    crate::welcome::try_remember(state, root, &name, false).map_err(io_err)?;
    let dir = directory(state).join(source_id(root));
    publish(&dir.join("source"), source.as_bytes())?;
    publish(
        &binding_path(state, &handle)?,
        &serde_json::to_vec(&b).map_err(|e| e.to_string())?,
    )?;
    Ok(out)
}

/// Bind a handwritten item once from its source checkout, guarded by its displayed digest.
///
/// # Errors
/// A different revision, ambiguous item, unavailable peer or unreadable state.
pub fn bind(
    state: &Path,
    root: &Path,
    upstream: &str,
    id: &str,
    digest: &str,
) -> Result<ThreadSummary, String> {
    let _lock = lock_project(state, root)?;
    let up = upstreams(root)?
        .into_iter()
        .find(|u| u.name == upstream)
        .ok_or("unknown upstream")?;
    let path = outbox_file(root, &up)?;
    let current = fs::read_to_string(&path).map_err(io_err)?;
    let item = parse_outbox(&current)
        .into_iter()
        .find(|i| i.id == id)
        .ok_or("unknown item")?;
    if item.ambiguous {
        return Err("ambiguous request id: give each heading a unique id".into());
    }
    if item.digest != digest {
        return Err("stale revision: refresh the outbox".into());
    }
    let handle = match item.incarnation {
        Some(h) => h,
        None => {
            let marked = mark(state, root, &up, &current, id, true, None)?;
            let h = parse_outbox(&marked)
                .into_iter()
                .find(|i| i.id == id)
                .and_then(|i| i.incarnation)
                .ok_or("missing marker")?;
            publish(&path, marked.as_bytes())?;
            h
        }
    };
    drop(_lock);
    let (b, _) = route(state, root, &handle)?;
    let _edge = lock_edge(state, &b, true)?;
    request(&b).map_err(RequestProblem::message)?;
    if b.source != canonical(root) || b.upstream != upstream || b.original.id != id {
        return Err("stale binding: marker belongs to another request".into());
    }
    let page = read(state, &b, None)?;
    if let Some(reason) = &page.summary.problem
        && !closed(&page.status)
    {
        return Err(reason.clone());
    }
    Ok(page.summary)
}

enum RequestProblem {
    Unavailable(String),
    ChangedEdge,
    Withdrawn,
    Ambiguous,
}

impl RequestProblem {
    fn message(self) -> String {
        match self {
            Self::Unavailable(why) => format!("unreadable request: {why}"),
            Self::ChangedEdge => "stale binding: the declared upstream changed".into(),
            Self::Withdrawn => "closed thread: request withdrawn or marker changed".into(),
            Self::Ambiguous => "ambiguous request marker".into(),
        }
    }
}

fn request(b: &Binding) -> Result<Item, RequestProblem> {
    let root = Path::new(&b.source);
    let declared = upstreams(root).map_err(RequestProblem::Unavailable)?;
    let up = declared
        .iter()
        .find(|u| {
            u.name == b.upstream
                && u.outbox == b.outbox
                && u.path.as_ref().is_some_and(|p| canonical(p) == b.target)
        })
        .ok_or(RequestProblem::ChangedEdge)?;
    let read = |up: &Declared| -> Result<Vec<Item>, RequestProblem> {
        let path = outbox_file(root, up).map_err(RequestProblem::Unavailable)?;
        match fs::read_to_string(path) {
            Ok(text) => Ok(parse_outbox(&text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(RequestProblem::Unavailable(e.to_string())),
        }
    };
    let mut matched = read(up)?
        .into_iter()
        .filter(|i| i.incarnation.as_deref() == Some(&b.handle));
    let item = matched.next().ok_or(RequestProblem::Withdrawn)?;
    if matched.next().is_some() || item.id != b.original.id || item.ambiguous {
        return Err(RequestProblem::Ambiguous);
    }
    for other in declared.iter().filter(|other| other.name != up.name) {
        if read(other)?
            .iter()
            .any(|i| i.incarnation.as_deref() == Some(&b.handle))
        {
            return Err(RequestProblem::Ambiguous);
        }
    }
    Ok(item)
}

fn closed(s: &Status) -> bool {
    matches!(
        s,
        Status::Fixed { .. } | Status::Declined { .. } | Status::Filed { .. }
    )
}

fn records<'a>(ledger: &'a super::Ledger, h: &str) -> &'a [Stored] {
    ledger.messages.get(h).map_or(&[], Vec::as_slice)
}

struct View {
    item: Item,
    revision: String,
    status: Status,
    available: bool,
    problem: Option<String>,
    last_observed: u64,
    messages: Vec<Message>,
    rechecks: Vec<(u64, speccoder_core::feedback::RecheckReceipt)>,
}

fn view(state: &Path, b: &Binding) -> View {
    let mut v = View {
        item: b.original.clone(),
        revision: b.revision.clone(),
        status: b
            .inherited
            .as_ref()
            .map_or(Status::NotSeen, |d| d.status.clone()),
        available: true,
        problem: None,
        last_observed: b.created,
        messages: Vec::new(),
        rechecks: Vec::new(),
    };
    if Path::new(&b.source).is_dir() {
        match request(b) {
            Ok(item) => {
                v.revision = revision(&item);
                v.item = clean(item);
            }
            Err(e) => {
                v.available = !matches!(e, RequestProblem::Unavailable(_));
                v.problem = Some(e.message());
            }
        }
    } else {
        v.available = false;
        v.problem = Some("source project unavailable".into());
    }
    for (role, p, store) in [
        ("source", &b.source, &b.source_store),
        ("target", &b.target, &b.target_store),
    ] {
        let path = Path::new(p);
        if !path.is_dir() {
            v.available = false;
            v.problem = Some(format!("{role} project unavailable"));
        }
        match super::load_file(&state.join(store).join("feedback.json")) {
            Ok(l) => {
                if role == "source"
                    && let Some(trials) = l.trials.get(&b.handle)
                {
                    v.rechecks.extend(
                        trials
                            .values()
                            .filter_map(super::recheck::Trial::entry)
                            .map(|(id, r)| (id, r.clone())),
                    );
                }
                if role == "target" {
                    let key = format!("{}#{}@{}", b.source, b.original.id, b.handle);
                    if let Some(d) = l.decisions.get(&key) {
                        v.status = d.status.clone();
                        v.last_observed = v.last_observed.max(d.at);
                    }
                }
                for record in records(&l, &b.handle)
                    .iter()
                    .filter(|r| r.message.author == role)
                {
                    v.last_observed = v.last_observed.max(record.message.at);
                    v.messages.push(record.message.clone());
                }
            }
            Err(e) => {
                v.available = false;
                v.problem = Some(format!("unreadable {role} store: {e}"));
            }
        }
    }
    if !v.available && matches!(v.status, Status::NotSeen) {
        v.status = Status::Unknown {
            why: v.problem.clone().unwrap_or_default(),
        };
    }
    if v.problem.is_none() && closed(&v.status) {
        v.problem = Some("closed thread: request has a final decision".into());
    }
    v
}

fn other(role: &str) -> &'static str {
    if role == "source" { "target" } else { "source" }
}

fn summary(b: &Binding, v: &View) -> ThreadSummary {
    let answered: BTreeSet<_> = v
        .messages
        .iter()
        .filter_map(|m| m.parent.as_deref())
        .collect();
    let pending: BTreeSet<_> = v
        .messages
        .iter()
        .filter(|m| {
            m.revision == v.revision
                && m.kind == MessageKind::Question
                && !answered.contains(m.id.as_str())
        })
        .map(|m| other(&m.author).to_owned())
        .collect();
    ThreadSummary {
        handle: b.handle.clone(),
        revision: v.revision.clone(),
        peer_available: v.available,
        last_observed_at: Some(if v.available && v.problem.is_none() {
            now()
        } else {
            v.last_observed
        }),
        problem: v.problem.clone(),
        pending_for: if closed(&v.status)
            || v.problem
                .as_ref()
                .is_some_and(|p| p.starts_with("closed thread"))
        {
            Vec::new()
        } else {
            pending.into_iter().collect()
        },
    }
}

/// Retain the last confirmed peer observation in the reader's own state. The
/// receipt history remains authoritative if local freshness cannot be cached.
fn freshness(state: &Path, b: &Binding, role: &str, info: &mut ThreadSummary) {
    use std::time::{SystemTime, UNIX_EPOCH};
    let store = if role == "source" {
        &b.source_store
    } else {
        &b.target_store
    };
    let dir = state.join(store).join("feedback-seen");
    let file = dir.join(format!("{}-{role}", b.handle));
    let previous = file
        .metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    if info.peer_available && info.problem.is_none() {
        let instant = SystemTime::now();
        let at = instant
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if previous.is_none_or(|p| p < at)
            && fs::create_dir_all(dir).is_ok()
            && let Ok(f) = OpenOptions::new().create(true).append(true).open(file)
        {
            let _ = f.set_modified(instant);
        }
        info.last_observed_at = Some(at);
    } else {
        info.last_observed_at = info.last_observed_at.max(previous);
    }
}

pub(super) fn item_summary(
    state: &Path,
    here: &Path,
    source: &Path,
    up: &Declared,
    item: &Item,
) -> Option<ThreadSummary> {
    let handle = item.incarnation.as_ref()?;
    let result = route(state, here, handle).and_then(|(b, role)| {
        if b.source != canonical(source) || b.upstream != up.name || b.original.id != item.id {
            return Err("stale binding: marker belongs to another request".into());
        }
        let _edge = lock_edge(state, &b, true)?;
        let v = view(state, &b);
        let mut info = summary(&b, &v);
        freshness(state, &b, role, &mut info);
        Ok(info)
    });
    Some(result.unwrap_or_else(|e| ThreadSummary {
        handle: String::new(),
        revision: revision(item),
        pending_for: Vec::new(),
        peer_available: false,
        last_observed_at: None,
        problem: Some(e),
    }))
}

/// An incoming request previously observed by this target can still be
/// listed when its source checkout is temporarily inaccessible.
pub(super) fn include_unavailable(
    state: &Path,
    here: &Path,
    requests: &mut Vec<speccoder_core::feedback::Request>,
) {
    let dir = crate::worktree::project_state_dir(state, here).join("feedback-seen");
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let listed: BTreeSet<_> = requests
        .iter()
        .filter_map(|r| r.thread.as_ref().map(|t| t.handle.clone()))
        .collect();
    let mut missing = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(handle) = name.to_str().and_then(|s| s.strip_suffix("-target")) else {
            continue;
        };
        if listed.contains(handle) {
            continue;
        }
        let Ok((b, "target")) = route(state, here, handle) else {
            continue;
        };
        let Ok(page) = thread(state, here, handle, None) else {
            continue;
        };
        if page.summary.peer_available {
            continue;
        }
        let source = Path::new(&b.source)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        missing.push(speccoder_core::feedback::Request {
            source,
            path: b.source,
            item: page.request,
            status: page.status,
            changed: false,
            thread: Some(page.summary),
        });
    }
    missing.sort_by(|a, b| (&a.path, &a.item.id).cmp(&(&b.path, &b.item.id)));
    requests.extend(missing);
}

// A cursor pins both authors' high-water marks; concurrent appends cannot
// shift or duplicate rows in the remainder of an existing snapshot.
fn page_cursor(
    handle: &str,
    cursor: Option<&str>,
    v: &View,
) -> Result<(u64, u64, u64, usize), String> {
    if let Some(c) = cursor {
        let parts: Vec<_> = c.split(':').collect();
        if let [h, s, t, r, n] = parts.as_slice()
            && *h == handle
            && let (Ok(s), Ok(t), Ok(r), Ok(n)) = (s.parse(), t.parse(), r.parse(), n.parse())
        {
            return Ok((s, t, r, n));
        }
        return Err("invalid feedback page cursor; refresh the thread".into());
    }
    let high = |role: &str| {
        v.messages
            .iter()
            .filter(|m| m.author == role)
            .map(|m| m.sequence)
            .max()
            .unwrap_or(0)
    };
    Ok((
        high("source"),
        high("target"),
        v.rechecks.iter().map(|(seq, _)| *seq).max().unwrap_or(0),
        0,
    ))
}

fn read(state: &Path, b: &Binding, cursor: Option<&str>) -> Result<FeedbackThread, String> {
    let v = view(state, b);
    let info = summary(b, &v);
    let (s, t, r, offset) = page_cursor(&b.handle, cursor, &v)?;
    let mut receipts = v.rechecks;
    receipts.retain(|(seq, _)| *seq <= r);
    receipts.sort_unstable_by_key(|(seq, _)| std::cmp::Reverse(*seq));
    if cursor.is_some()
        && (!v.available
            || receipts.len() as u64 != r
            || [("source", s), ("target", t)].iter().any(|(role, bound)| {
                v.messages
                    .iter()
                    .filter(|m| &m.author == role && m.sequence <= *bound)
                    .count() as u64
                    != *bound
            }))
    {
        return Err("page snapshot unavailable: refresh the thread".into());
    }
    let mut messages: Vec<_> = v
        .messages
        .into_iter()
        .filter(|m| m.sequence <= if m.author == "source" { s } else { t })
        .collect();
    // Questions have no parent and answers can name only a question.
    messages.sort_by(|a, b| {
        (a.parent.is_some(), &a.author, a.sequence).cmp(&(
            b.parent.is_some(),
            &b.author,
            b.sequence,
        ))
    });
    let rows = messages.len().max(receipts.len());
    if offset > rows {
        return Err("page no longer available: refresh the thread".into());
    }
    let end = offset.saturating_add(PAGE).min(rows);
    let next_cursor = (end < rows).then(|| format!("{}:{s}:{t}:{r}:{end}", b.handle));
    Ok(FeedbackThread {
        summary: info,
        source: b.source.clone(),
        target: b.target.clone(),
        request: v.item,
        status: v.status,
        recheck_attached: b.origin.is_some(),
        rechecks: receipts
            .into_iter()
            .skip(offset)
            .take(PAGE)
            .map(|(_, receipt)| receipt)
            .collect(),
        messages: messages.into_iter().skip(offset).take(PAGE).collect(),
        next_cursor,
    })
}

/// Read a local conversation without contacting an agent or a network service.
///
/// # Errors
/// Unknown handle, different participant, unreadable route or invalid cursor.
pub fn thread(
    state: &Path,
    root: &Path,
    handle: &str,
    cursor: Option<&str>,
) -> Result<FeedbackThread, String> {
    let (b, role) = route(state, root, handle)?;
    let _edge = lock_edge(state, &b, true)?;
    let mut page = read(state, &b, cursor)?;
    freshness(state, &b, role, &mut page.summary);
    Ok(page)
}

/// Atomically publish one sender-owned message or replay its original receipt.
///
/// # Errors
/// Invalid text or parent, duplicate operation with changed input, stale
/// revision, withdrawn request or unobservable peer state.
pub fn reply(
    state: &Path,
    root: &Path,
    handle: &str,
    input: ReplyInput<'_>,
) -> Result<Message, String> {
    let (b, role) = route(state, root, handle)?;
    // Every writer locks in the same order. Locks are host state files;
    // only the sender's ledger is modified, and old status/outbox writers
    // take their respective lock as well.
    let _held = lock_edge(state, &b, false)?;
    if input.operation_id.is_empty()
        || input.operation_id.len() > 128
        || !input
            .operation_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(
            "operation_id must be 1–128 ASCII letters, digits, dot, underscore or dash".into(),
        );
    }
    let digest = sha256_hex(
        &serde_json::to_vec(&(input.revision, input.kind, input.parent, input.text))
            .map_err(|e| e.to_string())?,
    );
    let store = if role == "source" {
        &b.source_store
    } else {
        &b.target_store
    };
    if store_id(state, root) != *store {
        return Err("stale binding: caller's repository identity changed".into());
    }
    let owned_file = state.join(store).join("feedback.json");
    let mut mine = super::load_file(&owned_file)?;
    if let Some(old) = records(&mine, handle)
        .iter()
        .find(|r| r.message.author == role && r.message.operation_id == input.operation_id)
    {
        if old.input_digest == digest {
            return Ok(old.message.clone());
        }
        return Err("operation conflict: operation_id already used with different content".into());
    }
    let v = view(state, &b);
    if let Some(e) = v.problem {
        return Err(e);
    }
    if v.revision != input.revision {
        return Err(format!(
            "stale revision: refresh the thread ({})",
            v.revision
        ));
    }
    let text = crate::approvals::present::escape(&crate::secrets::mask_out(input.text.trim()));
    if text.is_empty() || text.len() > LIMIT {
        return Err("message must contain 1–4096 bytes of masked text".into());
    }
    let valid_parent = match (input.kind, input.parent) {
        (MessageKind::Question, None) => true,
        (MessageKind::Answer, Some(parent)) => v.messages.iter().any(|m| {
            m.id == parent
                && m.kind == MessageKind::Question
                && m.author != role
                && m.revision == input.revision
        }),
        _ => false,
    };
    if !valid_parent {
        return Err("mismatched parent: an answer must name a question from the other project on the current revision".into());
    }
    let out = mine.messages.entry(handle.to_owned()).or_default();
    let sequence = out
        .iter()
        .rev()
        .find(|r| r.message.author == role)
        .map_or(Some(1), |r| r.message.sequence.checked_add(1))
        .ok_or("message sequence exhausted")?;
    let message = Message {
        id: format!("{handle}:{role}:{sequence}"),
        revision: v.revision,
        author: role.into(),
        kind: input.kind,
        parent: input.parent.map(str::to_owned),
        text,
        at: now(),
        sequence,
        operation_id: input.operation_id.into(),
    };
    out.push(Stored {
        message: message.clone(),
        input_digest: digest,
    });
    publish(
        &owned_file,
        &serde_json::to_vec_pretty(&mine).map_err(|e| e.to_string())?,
    )?;
    Ok(message)
}

/// Verify the current request and immutable upstream proposal under its edge lock.
fn checked_proposal(state: &Path, root: &Path, b: &Binding) -> Result<String, String> {
    let item = request(b).map_err(RequestProblem::message)?;
    if revision(&item) != b.revision {
        return Err("request changed after the consumer check was captured".into());
    }
    let ledger = super::load_file(&state.join(&b.target_store).join("feedback.json"))?;
    let proposal = ledger
        .decisions
        .get(&decision_key(root, &item))
        .ok_or("awaiting an upstream fix proposal")?;
    if item.digest != proposal.digest {
        return Err("the proposal refers to a different request revision".into());
    }
    let Status::Fixed { commit, .. } = &proposal.status else {
        return Err("awaiting an upstream fix proposal".into());
    };
    Ok(commit.clone())
}

fn consumer_binding(state: &Path, root: &Path, handle: &str) -> Result<Binding, String> {
    let (b, role) = route(state, root, handle)?;
    if role != "source" {
        return Err("only the reporting consumer can run its frozen check".into());
    }
    Ok(b)
}

pub(super) fn recheck_inputs(
    state: &Path,
    root: &Path,
    handle: &str,
) -> Result<(super::recheck_runner::Origin, PathBuf, String), String> {
    let b = consumer_binding(state, root, handle)?;
    let _edge = lock_edge(state, &b, true)?;
    let commit = checked_proposal(state, root, &b)?;
    let origin = b
        .origin
        .ok_or("this request has no frozen check attached at report time")?;
    Ok((origin, PathBuf::from(b.target), commit))
}

/// A claim is admitted against the live proposal. Source withdrawal and a new
/// target proposal serialize with this write. Sandbox execution holds no edge lock.
pub(super) fn claim_recheck(
    state: &Path,
    root: &Path,
    handle: &str,
    key: &str,
    candidate: &str,
) -> Result<(), String> {
    let b = consumer_binding(state, root, handle)?;
    let _edge = lock_edge(state, &b, false)?;
    if checked_proposal(state, root, &b)? != candidate {
        return Err("upstream proposal changed; preview the current candidate".into());
    }
    let mut ledger = super::load(state, root)?;
    ledger
        .trials
        .entry(handle.to_owned())
        .or_default()
        .insert(key.to_owned(), super::recheck::Trial::Started);
    super::save(state, root, &ledger)
}
