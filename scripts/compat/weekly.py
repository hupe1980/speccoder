#!/usr/bin/env python3
"""Resolve a weekly release once and report every requested candidate independently."""
import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

import probe


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("format", choices=probe.FORMATS)
    parser.add_argument("release")
    parser.add_argument("output", type=Path)
    parser.add_argument("--source", default="")
    args = parser.parse_args()
    probe.outside_reviewed(args.output)
    args.output.mkdir(parents=True, exist_ok=True)
    path = None
    try:
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            release, source = probe.resolve(args.format, args.release, args.source, path, probe.isolated(path))
    except (OSError, ValueError, RuntimeError, KeyError, subprocess.SubprocessError) as error:
        detail = str(error).replace(str(Path.home()), "<home>")
        if path is not None:
            detail = detail.replace(str(path.resolve()), "<scratch>")
        report_path = args.output / "resolve.report.json"
        probe.outside_reviewed(report_path)
        if report_path.exists() or report_path.is_symlink():
            raise ValueError("resolve report exists; choose a fresh output directory") from error
        probe.json_file(report_path, probe.incomplete_weekly(args.format, args.release, args.source, "resolve", detail))
        return 1
    profiles = ["codex", "claude"] if args.format == "speckit" else ["claude,agents"]
    failed = False
    for profile in profiles:
        name = release + "-" + profile if args.format == "speckit" else release
        result = subprocess.run([sys.executable, Path(probe.__file__), "capture", args.format, release,
                                 "--source", source, "--profile", profile, "--dest", args.output / name])
        failed |= result.returncode != 0
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
