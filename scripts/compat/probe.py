#!/usr/bin/env python3
"""Stage and compare exact upstream fixtures. Online acquisition and offline replay are separate."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
REVIEWED = tuple(ROOT / "crates" / rel for rel in (
    "speccoder-speckit/tests/fixtures/compat", "speccoder-openspec/tests/fixtures", "speccoder-kiro/tests/fixtures",
))
SPEC_REPO = "https://github.com/github/spec-kit.git"
NPM = "https://registry.npmjs.org"
PACKAGE = "@fission-ai/openspec"
CHANGE = "add-farewell-and-locale"
VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+")
FORMATS = ("speckit", "openspec")
SUITES = {
    "speckit": [("speccoder-runtime", "compat", "current_profile_selection_tasks_and_skills")],
    "openspec": [("speccoder-openspec", "fixtures", "every_supported_release_agrees_with_speccoders_parse"),
                 ("speccoder-runtime", "compat", "openspec_profile_planning_entry_points")],
}
CAPABILITIES = {
    "speckit": ["feature_selection", "task_states", "planning_skill_location"],
    "openspec": ["change_selection", "strict_validation", "task_counts_and_positions", "planning_router_refusal", "direct_proposal"],
}


class Mismatch(ValueError):
    """The acquired fixture disagrees with a required observation."""


def checked(args, cwd, env):
    result = subprocess.run([str(a) for a in args], cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                            capture_output=True, text=True, timeout=600)
    if result.returncode:
        # Keep a bounded, actionable diagnostic without storing project or install logs.
        raise RuntimeError(f"{Path(args[0]).name} exited {result.returncode}: {(result.stderr or result.stdout).strip()[-900:]}")
    return result.stdout.strip()


def json_file(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n")


def incomplete_weekly(fmt, release, source, stage, detail):
    command = ["python3", "scripts/compat/weekly.py", fmt, release]
    repeat = shlex.join(command) + ' "${ARTIFACT_DIR:?set ARTIFACT_DIR to a new output directory}"'
    if source:
        repeat += " --source " + shlex.quote(source)
    return {
        "origin": {"format": fmt, "release": release, "source": source or None},
        "stage": stage, "result": "incomplete",
        "replay": {"setup": "Run from the speccoder checkout.", "capture": repeat, "offline": None,
                   "tools": {"python": sys.version.split()[0]}, "speccoder_revision": os.environ.get("GITHUB_SHA")},
        "observations": [{"capability": "acquisition", "result": "incomplete", "detail": detail}],
    }


def isolated(work):
    home = work / "home"
    home.mkdir()
    return {
        "PATH": os.pathsep.join(p for p in os.get_exec_path() if os.path.isabs(p)),
        "HOME": str(home), "XDG_CONFIG_HOME": str(home / "config"), "XDG_DATA_HOME": str(home / "data"),
        "XDG_CACHE_HOME": str(home / "cache"), "XDG_STATE_HOME": str(home / "state"),
        "CI": "1", "LC_ALL": "C", "DO_NOT_TRACK": "1", "OPENSPEC_TELEMETRY": "0",
        "OPENSPEC_NO_UPDATE_CHECK": "1", "OPENSPEC_SKILLS_SCOPE": "project",
        "npm_config_ignore_scripts": "true", "npm_config_registry": NPM,
        "npm_config_userconfig": str(home / "user.npmrc"), "npm_config_globalconfig": str(home / "global.npmrc"),
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_TERMINAL_PROMPT": "0",
        "UV_NO_CONFIG": "1", "UV_NO_PROGRESS": "1", "UV_PYTHON_DOWNLOADS": "never",
        "PYTHONNOUSERSITE": "1", "PYTHONDONTWRITEBYTECODE": "1",
    }


def download(url):
    request = urllib.request.Request(url, headers={"User-Agent": "speccoder-format-compat"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def check_source(fmt, source):
    pattern = r"[0-9a-f]{40}" if fmt == "speckit" else r"sha512-[A-Za-z0-9+/]{86}=="
    if not isinstance(source, str) or not re.fullmatch(pattern, source):
        raise ValueError(f"invalid immutable {fmt} source")


def resolve(fmt, release, source, work, env):
    if release != "latest" and not VERSION.fullmatch(release):
        raise ValueError("release must be numeric major.minor.patch or latest")
    if source and release == "latest":
        raise ValueError("a pinned source needs a numeric release")
    if source:
        check_source(fmt, source)
        return release, source
    if fmt == "speckit":
        refs = checked(["git", "ls-remote", "--tags", SPEC_REPO, "refs/tags/v*" if release == "latest" else f"refs/tags/v{release}*"], work, env)
        tags = dict((parts[1], parts[0]) for parts in (line.split() for line in refs.splitlines()))
        if release == "latest":
            releases = [tag.removeprefix("refs/tags/v") for tag in tags if re.fullmatch(r"refs/tags/v\d+\.\d+\.\d+", tag)]
            release = max(releases, key=lambda x: tuple(map(int, x.split("."))))
        tag = f"refs/tags/v{release}"
        source = tags.get(tag + "^{}") or tags.get(tag)
        if not source:
            raise ValueError("release tag not found")
    else:
        metadata = json.loads(download(f"{NPM}/@fission-ai%2fopenspec/{release}"))
        if metadata["name"] != PACKAGE or (release != "latest" and metadata["version"] != release):
            raise ValueError("registry returned another package or release")
        release, source = metadata["version"], metadata["dist"]["integrity"]
    if not VERSION.fullmatch(release):
        raise ValueError("resolved release is not numeric")
    check_source(fmt, source)
    return release, source


def supported_build(config):
    build = config["build-system"]
    if build.get("build-backend") != "hatchling.build" or build.get("backend-path") or build.get("requires") != ["hatchling"]:
        raise ValueError("unsupported upstream build backend or build dependencies")
    hatch = config.get("tool", {}).get("hatch", {})

    def has_hooks(table):
        return isinstance(table, dict) and ("hooks" in table or any(has_hooks(v) for v in table.values()))

    if has_hooks(hatch):
        raise ValueError("upstream Hatch hooks are outside the supported build profile")


def speckit_tool(origin, work, env, locks, reuse):
    src, venv = work / "source", work / "venv"
    checked(["git", "init", "-q", src], work, env)
    checked(["git", "fetch", "--quiet", "--depth=1", SPEC_REPO, origin["source"]], src, env)
    if checked(["git", "rev-parse", "FETCH_HEAD^{commit}"], src, env) != origin["source"]:
        raise ValueError("fetched Git commit differs from source pin")
    checked(["git", "-c", "core.hooksPath=" + os.devnull, "checkout", "--quiet", "--detach", "FETCH_HEAD"], src, env)
    config = tomllib.loads((src / "pyproject.toml").read_text())
    project = config["project"]
    if project["name"] != "specify-cli" or project["version"] != origin["release"]:
        raise ValueError("verified Git object declares another release")
    supported_build(config)
    interpreter = str(venv / "bin/python")
    checked(["uv", "venv", "--python", sys.executable, venv], work, env)
    constraints = ["-c", reuse / "requirements.txt"] if reuse else []
    checked(["uv", "pip", "install", "--python", interpreter, "--only-binary=:all:", *constraints, "hatchling", *project["dependencies"]], work, env)
    locked = checked(["uv", "pip", "freeze", "--python", interpreter, "--quiet"], work, env)
    (locks / "requirements.txt").write_text(locked + "\n")
    checked(["uv", "build", "--no-build-isolation", "--python", interpreter, "--wheel", "-o", work / "wheels", src], work, env)
    wheel, = (work / "wheels").glob("*.whl")
    checked(["uv", "pip", "install", "--no-deps", "--python", interpreter, wheel], work, env)
    return venv / "bin/specify"


def openspec_tool(origin, work, env, locks, reuse):
    release = origin["release"]
    url = f"{NPM}/{PACKAGE}/-/openspec-{release}.tgz"
    archive = download(url)
    digest = "sha512-" + base64.b64encode(hashlib.sha512(archive).digest()).decode()
    if digest != origin["source"]:
        raise ValueError("downloaded OpenSpec tarball differs from pinned sha512 integrity")
    installer = work / "installer"
    installer.mkdir()
    json_file(installer / "package.json", {"name": "speccoder-compat", "private": True, "dependencies": {PACKAGE: release}})
    lock = installer / "package-lock.json"
    if reuse:
        shutil.copyfile(reuse / lock.name, lock)
    else:
        checked(["npm", "install", "--package-lock-only", "--ignore-scripts", "--no-audit", "--no-fund"], installer, env)
    packages = json.loads(lock.read_text())["packages"]
    entry = packages["node_modules/" + PACKAGE]
    if entry["version"] != release or entry["integrity"] != digest or entry["resolved"] != url:
        raise ValueError("npm lock entry differs from verified release")
    for path, dep in packages.items():
        if path and (not dep.get("resolved", "").startswith(NPM + "/") or not dep.get("integrity", "").startswith("sha512-")):
            raise ValueError("npm lock contains an unverified dependency")
    checked(["npm", "ci", "--ignore-scripts", "--no-audit", "--no-fund"], installer, env)
    shutil.copyfile(lock, locks / lock.name)
    return installer / "node_modules/.bin/openspec"


def check_links(root):
    for file in root.rglob("*"):
        if file.is_symlink() and (Path(os.readlink(file)).is_absolute() or not file.resolve(strict=True).is_relative_to(root.resolve())):
            raise Mismatch(f"skill link {file.relative_to(root)} leaves fixture")


def outside_reviewed(path):
    if any(path.resolve().is_relative_to(root.resolve()) for root in REVIEWED):
        raise ValueError("destination is inside the reviewed fixture corpus; choose a fresh candidate path")


def capture_speckit(tool, origin, project, dest, env):
    profile = origin["profile"]
    # Inspect the pinned CLI's grammar. Some historical releases used --ai.
    help_text = checked([tool, "init", "--help"], project, env)
    args = ["init", "--here", "--integration" if "--integration" in help_text else "--ai", profile,
            "--script", "sh", "--force", "--ignore-agent-tools"]
    if "--non-interactive" in help_text:
        args.append("--non-interactive")
    checked([tool, *args], project, env)
    check_links(project)
    opts = json.loads((project / ".specify/init-options.json").read_text())
    if opts.get("speckit_version") != origin["release"] or opts.get("integration", opts.get("ai")) != profile:
        raise Mismatch("init-options.json release or profile differs from requested initializer")
    skill = Path(".agents" if profile == "codex" else ".claude") / "skills/speckit-plan/SKILL.md"
    for rel in (Path(".specify/init-options.json"), Path(".specify/integration.json"),
                Path(".specify/memory/constitution.md"), skill):
        if not (project / rel).is_file():
            raise Mismatch(f"missing initializer output {rel}")
        if (project / rel).resolve() != project.resolve() / rel:
            raise Mismatch(f"initializer output {rel} is an alias; this profile expects a canonical file")
        (dest / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(project / rel, dest / rel)
    feature = dest / "specs/001-sample"
    feature.mkdir(parents=True)
    (feature / "spec.md").write_text("# Sample\n\n### User Story 1 - Greet a visitor (Priority: P1)\n\nReturn a greeting.\n")
    (feature / "plan.md").write_text("# Implementation Plan: Greeting\n")
    (feature / "tasks.md").write_text("# Tasks\n\n## Phase 1\n\n- [x] T001 [US1] Record input\n- [ ] T002 [US1] Parse greeting\n- [ ] T003 [US1] Format greeting\n- [ ] T004 [US1] Check greeting\n")
    json_file(dest / ".specify/feature.json", {"feature_directory": "specs/001-sample"})


def normalize(data, root):
    if isinstance(data, dict):
        return {key: normalize(value, root) for key, value in data.items() if key not in {"lastModified", "durationMs"}}
    if isinstance(data, list):
        return [normalize(value, root) for value in data]
    if isinstance(data, str):
        return data.replace(str(root.resolve()), ".")
    return data


def capture_openspec(tool, origin, project, dest, env):
    checked([tool, "init", "--tools", origin["profile"], "--no-animation", "."], project, env)
    check_links(project)
    reference = ROOT / "crates/speccoder-openspec/tests/fixtures/1.14.3/sample/openspec"
    for rel in ("specs/greeting", "changes/" + CHANGE):
        shutil.copytree(reference / rel, project / "openspec" / rel)
    for name, args in [
        ("list", ["list", "--json"]),
        ("validate-change2", ["validate", CHANGE, "--strict", "--json"]),
        ("instructions-apply-change2", ["instructions", "apply", "--change", CHANGE, "--json"]),
    ]:
        raw = checked([tool, *args], project, env)
        try:
            data = json.loads(raw)
        except ValueError as exc:
            raise Mismatch(f"{name}.json: invalid reference JSON: {exc}") from exc
        json_file(dest / "outputs" / (name + ".json"), normalize(data, project))
    check_links(project)
    for rel in ("openspec", ".agents", ".claude"):
        path = project / rel
        if path.is_dir():
            shutil.copytree(path, dest / "sample" / rel, symlinks=True)


def replay(fmt, fixture, rows=None):
    if rows is None:
        rows = []
    check_links(fixture)
    # Only the repository's Rust comparator executes during offline replay.
    env = dict(os.environ)
    env.pop("SPECCODER_COMPAT_VERSIONS", None)
    env.pop("SPECCODER_OPENSPEC_VERSIONS", None)
    env["SPECCODER_" + fmt.upper() + "_CANDIDATE"] = str(fixture.resolve())
    for package, suite, name in SUITES[fmt]:
        args = ["cargo", "test", "--locked", "--offline", "-p", package, "--test", suite,
                name, "--", "--exact", "--test-threads=1"]
        result = subprocess.run(args, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, text=True)
        if "test result: FAILED" in result.stdout:
            raise Mismatch(f"{name}: {result.stdout[-1500:]}")
        if result.returncode or not re.search(r"test result: ok\. 1 passed;", result.stdout):
            raise RuntimeError(f"{name} did not run successfully: {result.stdout[-900:]}")
        for capability in CAPABILITIES[fmt]:
            planning = capability in ("planning_router_refusal", "direct_proposal")
            if name == SUITES[fmt][-1 if planning else 0][2]:
                rows.append({"capability": capability, "result": "matched", "detail": name})
        if name == "openspec_profile_planning_entry_points":
            rows.append({"capability": "host_general_router", "result": "unsupported",
                         "detail": "Select speccoder spec propose for direct proposal planning."})
    return rows


def failure(report, exc, work):
    result = "mismatch" if isinstance(exc, Mismatch) else "incomplete"
    detail = str(exc).replace(str(work), "<scratch>").replace(str(ROOT), "<repository>").replace(str(Path.home()), "<home>")
    scope = next((name for _, _, name in SUITES[report["origin"]["format"]]
                  if detail.startswith(name + ":") or detail.startswith(name + " did not")), report["stage"])
    report["result"] = result
    report["observations"].append({"capability": scope, "result": result, "detail": detail})


def run(args):
    fmt = args.format
    profile = args.profile or ("claude" if fmt == "speckit" else "claude,agents")
    profiles = ("codex", "claude") if fmt == "speckit" else ("claude,agents",)
    if profile not in profiles:
        raise ValueError("invalid format profile")
    dest = args.dest.absolute() if args.dest else ROOT / "target/compat-candidates" / (fmt + "-" + (args.release if VERSION.fullmatch(args.release) else "release") + "-" + profile.replace(",", "-"))
    origin = {"format": fmt, "release": args.release, "profile": profile, "source": args.source}
    if args.mode == "replay":
        fixture = args.fixture.resolve()
        report = {"origin": {"format": fmt}, "stage": "compare", "result": "matched", "observations": []}
        try:
            check_links(fixture)
            try:
                recorded = json.loads((fixture / "origin.json").read_text())
                if not isinstance(recorded, dict) or recorded.get("format") != fmt or recorded.get("profile") not in profiles:
                    raise ValueError("format or profile differs from the accepted fixture layout")
                if not isinstance(recorded.get("release"), str) or not VERSION.fullmatch(recorded["release"]):
                    raise ValueError("missing numeric release")
                check_source(fmt, recorded.get("source"))
            except (OSError, ValueError) as exc:
                raise Mismatch(f"origin.json: {exc}") from exc
            report["origin"] = recorded
            replay(fmt, fixture, report["observations"])
        except (OSError, ValueError, KeyError, RuntimeError, subprocess.SubprocessError) as exc:
            failure(report, exc, fixture)
        print(json.dumps(report, indent=2))
        return 0 if report["result"] == "matched" else 1
    outside_reviewed(dest)
    report_path = dest.with_name(dest.name + ".report.json")
    locks_path = dest.with_name(dest.name + ".locks")
    if any(p.exists() or p.is_symlink() for p in (dest, report_path, locks_path)):
        raise ValueError("destination or report exists; choose a fresh candidate path")
    dest.parent.mkdir(parents=True, exist_ok=True)
    report = {"origin": origin, "stage": "resolve", "result": "incomplete", "observations": [],
              "replay": {"tools": {}, "speccoder_revision": None, "capture": None, "offline": None}}
    if args.mode == "capture":
        # Claim this prefix before staging. A competing writer cannot publish another result here.
        with report_path.open("x") as stream:
            json.dump({**report, "observations": [{"capability": "capture", "result": "incomplete",
                       "detail": "The probe has not finished."}]}, stream, indent=2)
    with tempfile.TemporaryDirectory(prefix="speccoder-compat-", dir=dest.parent) as temp:
        work = Path(temp).resolve()
        env = isolated(work)
        staged, project, locks = work / "fixture", work / "project", work / "locks"
        for path in (staged, project, locks):
            path.mkdir()
        try:
            report["replay"]["speccoder_revision"] = checked(["git", "rev-parse", "HEAD"], ROOT, env)
            report["replay"]["worktree_modified"] = bool(checked(["git", "status", "--porcelain", "--untracked-files=normal"], ROOT, env))
            release, source = resolve(fmt, args.release, args.source, work, env)
            origin.update(release=release, source=source)
            if args.mode == "resolve":
                print(json.dumps(origin))
                return 0
            # The report can travel in a tarball; keep the commands independent of CI paths.
            artifact = '"${ARTIFACT_DIR:?set ARTIFACT_DIR to the directory containing this report}"/'
            command = [f"scripts/{fmt}-fixture.sh", release, "--source", source, "--profile", profile]
            report["replay"]["setup"] = "Run from the speccoder checkout. Set ARTIFACT_DIR to the absolute directory containing this report."
            report["replay"]["capture"] = shlex.join(command) + " --dest " + artifact + shlex.quote(dest.name + "-repeat")
            report["stage"] = "acquire"
            report["replay"]["tools"]["python"] = sys.version.split()[0]
            for t in (["git", "uv"] if fmt == "speckit" else ["node", "npm"]):
                report["replay"]["tools"][t] = checked([t, "--version"], work, env)
            if fmt == "speckit":
                tool = speckit_tool(origin, work, env, locks, args.locks)
                capture = capture_speckit
            else:
                tool = openspec_tool(origin, work, env, locks, args.locks)
                capture = capture_openspec
            report["stage"] = "generate"
            capture(tool, origin, project, staged, env)
            json_file(staged / "origin.json", origin)
            (staged / "VERSION").write_text(release + "\n")
            report["stage"] = "compare"
            for t in ("cargo", "rustc"):
                report["replay"]["tools"][t] = checked([t, "--version"], ROOT, os.environ)
            replay(fmt, staged, report["observations"])
            locks.rename(locks_path)
            staged.rename(dest)
            report["replay"]["capture"] += " --locks " + artifact + shlex.quote(locks_path.name)
            report["replay"]["offline"] = "python3 scripts/compat/probe.py replay " + fmt + " " + artifact + shlex.quote(dest.name)
            report.update(stage="complete", result="matched")
        except (OSError, RuntimeError, ValueError, KeyError, subprocess.SubprocessError) as exc:
            failure(report, exc, work)
        finished = work / "completed-report.json"
        json_file(finished, report)
        finished.replace(report_path)
    print(json.dumps(report, indent=2))
    return 0 if report["result"] == "matched" else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["capture", "resolve", "replay"])
    parser.add_argument("format", choices=FORMATS)
    parser.add_argument("value", help="numeric release, latest, or fixture path for replay")
    parser.add_argument("--dest", type=Path)
    parser.add_argument("--profile")
    parser.add_argument("--source", help="full Spec Kit commit or OpenSpec sha512 SRI")
    parser.add_argument("--locks", type=Path, help="dependency locks from an earlier capture")
    args = parser.parse_args()
    args.release, args.fixture = args.value, Path(args.value)
    return run(args)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, RuntimeError, KeyError) as error:
        sys.exit(str(error))
