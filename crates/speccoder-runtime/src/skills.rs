//! Installed Agent Skills: `SKILL.md` files under `.claude/skills/`
//! and `.agents/skills/`, as spec formats install their commands.
//!
//! speccoder hosts the planning skills (`speckit-specify`, `-clarify`,
//! `-plan`, `-tasks`, `-analyze`, `-checklist`, `-constitution`, and others)
//! with its own model and policy. It refuses the ones it does itself, with
//! evidence (`speckit-implement` → `speccoder run`, `speckit-converge` →
//! `speccoder converge`), and the ones that reach outside the repository.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::format::Planning;

/// Why a repository skill is not hosted while it waits for trust.
pub const UNTRUSTED: &str = "it waits for your trust: what a checkout tells agents runs only once you trusted it (speccoder trust)";

/// Where skills are installed, relative to the project root.
pub const DIRS: [&str; 2] = [".claude/skills", ".agents/skills"];

/// One installed skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skill {
    /// `name` from the frontmatter (else the directory name).
    pub name: String,
    /// `description` from the frontmatter.
    pub description: String,
    /// The `SKILL.md`, relative to the root.
    pub path: String,
    /// `user-invocable` is not `false`.
    pub invocable: bool,
    /// Why speccoder will not host it, if it will not.
    pub refused: Option<String>,
}

/// Skills speccoder does not host in a project of the reference format, and
/// what to use instead.
#[must_use]
pub fn refusal(name: &str) -> Option<String> {
    (crate::format::reference().planning().refused)(name)
}

/// The frontmatter's simple `key: value` lines and the body after it.
#[must_use]
pub fn split(text: &str) -> (Vec<(String, String)>, String) {
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return (Vec::new(), text.to_owned());
    };
    let Some(end) = rest.find("\n---") else {
        return (Vec::new(), text.to_owned());
    };
    let fields = rest[..end]
        .lines()
        .filter(|l| !l.starts_with(' ') && !l.starts_with('\t'))
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| {
            let v = v.trim().trim_matches('"').trim_matches('\'').to_owned();
            (k.trim().to_owned(), v)
        })
        .collect();
    let body = rest[end + 4..].trim_start_matches(['\r', '\n']).to_owned();
    (fields, body)
}

/// Every installed skill under `root`, by name, for a project of the
/// reference format.
#[must_use]
pub fn discover(root: &Path) -> Vec<Skill> {
    discover_with(root, crate::format::reference().planning())
}

/// [`discover`] for a project whose format hosts `planning`.
#[must_use]
pub fn discover_with(root: &Path, planning: &Planning) -> Vec<Skill> {
    let Ok(root) = root.canonicalize() else {
        return Vec::new();
    };
    let mut out: Vec<Skill> = Vec::new();
    let mut linked = Vec::new();
    for dir in DIRS {
        let folder = root.join(dir);
        // Never enumerate a skill root through a link. Shared installs
        // are enumerated directly under the real .agents/skills directory.
        if folder.canonicalize().ok().as_ref() != Some(&folder) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for e in entries {
            let item = e.path();
            let file = item.join("SKILL.md");
            let dirname = e.file_name().to_string_lossy().into_owned();
            let path = format!("{dir}/{dirname}/SKILL.md");
            let Ok(kind) = e.file_type() else { continue };
            let is_link = if kind.is_dir() {
                let Ok(meta) = file.symlink_metadata() else {
                    continue;
                };
                if !meta.is_symlink() && !meta.is_file() {
                    continue;
                }
                meta.is_symlink()
            } else if kind.is_symlink() {
                if dir == DIRS[0]
                    && item
                        .canonicalize()
                        .is_ok_and(|target| target.parent() == Some(root.join(DIRS[1]).as_path()))
                {
                    continue;
                }
                true
            } else {
                continue;
            };
            if is_link {
                // A link's target does not supply even its public name or description.
                if !dirname.contains(':') {
                    linked.push(Skill {
                        name: dirname,
                        path,
                        description: String::new(),
                        refused: Some("install a regular project skill under .agents/skills/ or .claude/skills/".to_owned()),
                        invocable: false,
                    });
                }
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let (fields, _) = split(&text);
            let get = |k: &str| fields.iter().find(|(f, _)| f == k).map(|(_, v)| v.clone());
            let name = get("name").unwrap_or(dirname);
            // `<ext>:<skill>` names an extension's skill: no other may wear it.
            if name.contains(':') {
                continue;
            }
            if out.iter().any(|s| s.name == name) {
                continue; // the first directory wins
            }
            out.push(Skill {
                refused: (planning.refused)(&name),
                description: get("description").unwrap_or_default(),
                path,
                invocable: get("user-invocable").is_none_or(|v| v != "false"),
                name,
            });
        }
    }
    for skill in linked {
        if out.iter().all(|other| other.name != skill.name) {
            out.push(skill);
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// [`discover_with`] with the project's extensions, as trusted in the
/// state directory `state`: a trusted extension's skills join as
/// `<ext>:<skill>`. A Spec Kit extension's commands are installed skills
/// already, run only when a person asks.
#[must_use]
pub fn discover_trusted(root: &Path, planning: &Planning, state: &Path) -> Vec<Skill> {
    use speccoder_core::extensions::ExtensionSource;
    let mut out = discover_with(root, planning);
    // A repository skill is hosted only when every file of it is trusted
    // as it is now, and it is no link.
    let folders: Vec<&str> = out
        .iter()
        .map(|s| s.path.strip_suffix("SKILL.md").unwrap_or(&s.path))
        .collect();
    let ok = crate::agent_files::skills_trusted(root, state, &folders);
    for (s, ok) in out.iter_mut().zip(ok) {
        if s.refused.is_none() && !ok {
            s.refused = Some(UNTRUSTED.to_owned());
        }
    }
    let dir = crate::hooks::dir(state, root);
    for e in crate::extensions::load(root) {
        let trusted = e.usable()
            && crate::extensions::trust::state(&dir, &e)
                == speccoder_core::hooks::TrustState::Trusted;
        if e.source == ExtensionSource::AgentPlugins && trusted {
            {
                for (name, file) in &e.skills {
                    let text = std::fs::read_to_string(file).unwrap_or_default();
                    let (fields, _) = split(&text);
                    let rel = file
                        .strip_prefix(root)
                        .unwrap_or(file)
                        .to_string_lossy()
                        .replace('\\', "/");
                    out.push(Skill {
                        name: name.clone(),
                        description: fields
                            .iter()
                            .find(|(k, _)| k == "description")
                            .map(|(_, v)| v.clone())
                            .unwrap_or_default(),
                        path: rel,
                        invocable: true,
                        refused: None,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The skill's instruction with `$ARGUMENTS` replaced (Spec Kit's convention).
pub fn instruction(root: &Path, skill: &Skill, arguments: &str) -> Result<String, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let path: PathBuf = root.join(&skill.path);
    if !skill.name.contains(':')
        && (!path.starts_with(&root)
            || path.canonicalize().ok().as_ref() != Some(&path)
            || !path.is_file())
    {
        return Err("the installed skill must be a regular file inside the project".to_owned());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (_, body) = split(&text);
    Ok(body.replace("$ARGUMENTS", arguments))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_and_body_split_and_nested_keys_are_ignored() {
        let text = "---\nname: \"speckit-plan\"\ndescription: \"Plan it.\"\nmetadata:\n  author: \"x\"\nuser-invocable: true\n---\n\n## User Input\n\n$ARGUMENTS\n";
        let (fields, body) = split(text);
        assert_eq!(
            fields,
            [
                ("name".to_owned(), "speckit-plan".to_owned()),
                ("description".to_owned(), "Plan it.".to_owned()),
                ("metadata".to_owned(), String::new()),
                ("user-invocable".to_owned(), "true".to_owned()),
            ]
        );
        assert!(body.starts_with("## User Input"));
        assert!(refusal("speckit-implement").is_some() && refusal("speckit-plan").is_none());
    }
}
