#!/usr/bin/env python3
"""Archive finished fixtures with their original symlinks, file modes, reports and locks."""
import argparse
import json
from pathlib import Path
import tarfile

import probe


def finish(root, archive, fmt, release, source):
    probe.outside_reviewed(root)
    probe.outside_reviewed(archive)
    root.mkdir(parents=True, exist_ok=True)
    reports = sorted(root.glob("*.report.json"))
    if not reports:
        fallback = root / "setup.report.json"
        probe.json_file(fallback, probe.incomplete_weekly(fmt, release, source, "setup", "See the failed setup step."))
        reports.append(fallback)
    with tarfile.open(archive, "x:gz", dereference=False) as bundle:
        for report in reports:
            if report.is_symlink():
                raise ValueError(f"{report.name}: expected a regular report file")
            result = json.loads(report.read_text())
            print(f"- `{report.name}` — {result['stage']} · {result['result']}")
            for item in result["observations"]:
                print(f"  - {item['capability']} · {item['result']}")
            bundle.add(report, arcname=report.name)
            if result["result"] == "matched":
                prefix = report.name.removesuffix(".report.json")
                for name in (prefix, prefix + ".locks"):
                    folder = root / name
                    if folder.is_symlink() or not folder.is_dir():
                        raise ValueError(f"{name}: completed artifact directory is missing")
                    probe.check_links(folder)
                    bundle.add(folder, arcname=name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("format", choices=probe.FORMATS)
    parser.add_argument("release")
    parser.add_argument("root", type=Path)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--source", default="")
    args = parser.parse_args()
    finish(args.root, args.archive, args.format, args.release, args.source)
