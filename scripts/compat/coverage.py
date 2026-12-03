#!/usr/bin/env python3
"""Render and check the public table of reviewed compatibility fixtures."""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INDEX = ROOT / "scripts/compat/fixtures.json"
GUIDE = ROOT / "site/content/docs/integrations.md"
REPO = "https://github.com/hupe1980/speccoder/tree"
BEGIN = "<!-- reviewed-format-coverage -->"
END = "<!-- end-reviewed-format-coverage -->"


def checked_rows(rows):
    fixtures = set()
    for row in rows:
        fixture = ROOT / row["fixture"]
        if not fixture.is_dir() or fixture in fixtures:
            raise ValueError(f"{fixture}: absent or duplicated reviewed fixture")
        fixtures.add(fixture)
        if row["origin"] == "generated":
            origin = json.loads((fixture / "origin.json").read_text())
            if any(origin.get(key) != row[key] for key in ("format", "profile", "release", "source")):
                raise ValueError(f"{fixture}: captured origin differs from the index")
        for capability in row["capabilities"]:
            path, case = capability["test"].split("::")
            source = (ROOT / path).read_text()
            if not re.search(rf"^fn {re.escape(case)}\(", source, re.MULTILINE):
                raise ValueError(f"{fixture}: missing test {case} in {path}")
    corpus = {
        project for parent in (
            "speccoder-speckit/tests/fixtures/compat",
            "speccoder-openspec/tests/fixtures",
            "speccoder-kiro/tests/fixtures",
        ) for project in (ROOT / "crates" / parent).iterdir() if project.is_dir()
    }
    if fixtures != corpus:
        raise ValueError(f"reviewed index differs from fixture directories: {fixtures ^ corpus}")


def table(rows):
    groups = {}
    for row in rows:
        labels = ", ".join(item["capability"] for item in row["capabilities"])
        key = (row["format"], row["profile"], labels, row["origin"])
        name = row["release"] or row["profile"]
        if row["origin"] == "generated":
            url = (f"https://github.com/github/spec-kit/tree/{row['source']}" if row["format"] == "speckit"
                   else f"https://registry.npmjs.org/@fission-ai%2fopenspec/{row['release']}")
        else:
            revision = row["source"] or "main"
            url = f"{REPO}/{revision}/{row['fixture']}"
        groups.setdefault(key, []).append(f"[{name}]({url})")
    lines = ["| Format | Release or example layout | Profile | Checked behavior |",
             "|---|---|---|---|"]
    for (fmt, profile, labels, origin), links in groups.items():
        fmt = {"speckit": "Spec Kit", "openspec": "OpenSpec", "kiro": "Kiro / cc-sdd"}[fmt]
        profile = "Synthetic layout" if origin == "synthetic" else {
            "codex": "Codex", "claude": "Claude", "claude,agents": "Claude + agents",
            "claude+bug": "Claude + bug extension",
        }[profile]
        lines.append(f"| {fmt} | {', '.join(links)} | {profile} | {labels} |")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if the published table differs")
    args = parser.parse_args()
    rows = json.loads(INDEX.read_text())
    checked_rows(rows)
    text = GUIDE.read_text()
    head, body = text.split(BEGIN)
    _, tail = body.split(END)
    expected = f"{head}{BEGIN}\n\n{table(rows)}\n\n{END}{tail}"
    if args.check:
        if expected != text:
            raise SystemExit("Reviewed coverage changed. Run python3 scripts/compat/coverage.py.")
    else:
        GUIDE.write_text(expected)


if __name__ == "__main__":
    main()
