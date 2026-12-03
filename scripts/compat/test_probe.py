"""Offline controls for the online acquisition boundary and replay orchestration."""
import argparse
from contextlib import redirect_stdout
import io
import json
import runpy
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import artifact
import probe
import weekly


class ProbeControls(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.source = "a" * 40

    def capture(self, name):
        return argparse.Namespace(format="speckit", release="1.4.7", source=self.source,
                                  dest=self.root / name, profile="codex", mode="capture", locks=None)

    def test_same_pin_two_independent_captures_and_offline_replay(self):
        homes = []
        def pinned(origin, work, env, locks, reuse):
            self.assertEqual(origin["source"], self.source)
            self.assertTrue(Path(env["HOME"]).is_relative_to(work))
            self.assertNotIn("GITHUB_TOKEN", env)
            self.assertEqual(env["npm_config_ignore_scripts"], "true")
            homes.append(env["HOME"])
            return work / "generator"

        def command(args, cwd, env):
            if args[0] == "git":
                return "b" * 40 if "rev-parse" in args else ""
            if args[-1] == "--version":
                return "fixture tool 1.0"
            if args[-1] == "--help":
                return "--integration --non-interactive"
            self.assertEqual(args[1:4], ["init", "--here", "--integration"])
            for rel, value in {
                ".specify/init-options.json": '{"speckit_version":"1.4.7","integration":"codex"}',
                ".specify/integration.json": "{}",
                ".specify/memory/constitution.md": "# Constitution",
                ".agents/skills/speckit-plan/SKILL.md": "# Planning",
            }.items():
                f = cwd / rel
                f.parent.mkdir(parents=True, exist_ok=True)
                f.write_text(value)
            return ""

        def local_cargo(args, **kw):
            self.assertEqual(args[0], "cargo")
            self.assertIn("--offline", args)
            staged = Path(kw["env"]["SPECCODER_SPECKIT_CANDIDATE"])
            tasks = (staged / "specs/001-sample/tasks.md").read_text()
            self.assertEqual(tasks.count("- [x]"), 1)
            self.assertEqual(tasks.count("- [ ]"), 3)
            return probe.subprocess.CompletedProcess(args, 0, "test result: ok. 1 passed;")

        with patch.object(probe, "speckit_tool", pinned), patch.object(probe, "checked", command), \
                patch.object(probe.subprocess, "run", local_cargo), redirect_stdout(io.StringIO()):
            for name in ("first", "second"):
                self.assertEqual(probe.run(self.capture(name)), 0)
            # Replay must remain a file comparison when all upstream tools disappear.
            with patch.object(probe, "speckit_tool", side_effect=AssertionError), \
                    patch.object(probe, "download", side_effect=AssertionError):
                probe.replay("speckit", self.root / "first")
        self.assertNotEqual(*homes)
        def files(path):
            return {f.relative_to(path): f.read_bytes() for f in path.rglob("*") if f.is_file()}
        self.assertEqual(files(self.root / "first"), files(self.root / "second"))
        reports = [json.loads((self.root / (name + ".report.json")).read_text()) for name in ("first","second")]
        self.assertEqual(reports[0]["observations"], reports[1]["observations"])
        self.assertEqual(reports[0]["result"], "matched")

    def test_wrong_git_object_or_registry_bytes_never_reach_initialization(self):
        env = probe.isolated(self.root)
        def wrong_object(cmd, cwd, env):
            if cmd[1] == "rev-parse":
                return "f" * 40
            self.assertIn(cmd[1], ("init", "fetch"))
            return ""
        with patch.object(probe, "checked", wrong_object), self.assertRaisesRegex(ValueError, "differs"):
            probe.speckit_tool({"source": self.source}, self.root, env, self.root, None)
        with patch.object(probe, "download", return_value=b"different release bytes"), \
                patch.object(probe, "checked", side_effect=AssertionError), self.assertRaisesRegex(ValueError, "integrity"):
            probe.openspec_tool({"source":"sha512-" + "A" * 86 + "==", "release":"2.3.0"}, self.root, env, self.root, None)

    def test_only_the_plain_hatch_wheel_builder_is_accepted(self):
        config = {"build-system": {"build-backend": "hatchling.build", "requires": ["hatchling"]}}
        probe.supported_build(config)
        config["tool"] = {"hatch": {"build": {"targets": {"wheel": {"hooks": {"custom": {}}}}}}}
        with self.assertRaisesRegex(ValueError, "Hatch hooks"):
            probe.supported_build(config)

    def test_failed_acquisition_retains_only_diagnostic_and_preserves_reviewed_bytes(self):
        reviewed = self.root / "reviewed"
        reviewed.mkdir()
        (reviewed / "VERSION").write_text("1.0.0\n")
        args = self.capture("new")
        with patch.object(probe, "speckit_tool", side_effect=RuntimeError("repository unavailable")), \
                patch.object(probe, "checked", return_value="tool 1.0"), redirect_stdout(io.StringIO()):
            self.assertEqual(probe.run(args), 1)
        self.assertFalse(args.dest.exists())
        report = json.loads((self.root / "new.report.json").read_text())
        self.assertEqual((report["result"], report["stage"]), ("incomplete", "acquire"))
        self.assertIn("repository unavailable", report["observations"][0]["detail"])
        self.assertEqual(report["origin"]["source"], self.source)
        with self.assertRaisesRegex(ValueError, "exists"):
            probe.run(self.capture("reviewed"))
        self.assertEqual((reviewed / "VERSION").read_text(), "1.0.0\n")

    def test_new_children_and_aliases_of_reviewed_corpus_cannot_receive_any_probe_output(self):
        corpus = self.root / "reviewed"
        corpus.mkdir()
        (self.root / "alias").symlink_to(corpus, target_is_directory=True)
        with patch.object(probe, "REVIEWED", [corpus]):
            for dest in ("reviewed", "reviewed/new/row", "alias/new/row"):
                with self.assertRaisesRegex(ValueError, "inside the reviewed"):
                    probe.run(self.capture(dest))
            fresh = self.root / "weekly"
            for root, archive in [(corpus, fresh), (fresh, self.root / "alias/out.tar.gz")]:
                with self.assertRaisesRegex(ValueError, "inside the reviewed"):
                    artifact.finish(root, archive, "speckit", "latest", "")
            with patch.object(weekly.sys, "argv", ["weekly", "speckit", "latest", str(self.root / "alias/new")]):
                with self.assertRaisesRegex(ValueError, "inside the reviewed"):
                    weekly.main()
            self.assertFalse(fresh.exists())
        self.assertEqual(list(corpus.iterdir()), [])

    def test_capture_refuses_an_outside_link_before_copying_or_writing_controls(self):
        outside = self.root / "outside"
        outside.mkdir()
        (outside / "sentinel").write_text("preserved")
        for fmt in probe.FORMATS:
            project = self.root / fmt
            project.mkdir()
            (project / (".specify" if fmt == "speckit" else "openspec")).symlink_to(outside, target_is_directory=True)
            capture = probe.capture_speckit if fmt == "speckit" else probe.capture_openspec
            with patch.object(probe, "checked", return_value="--integration"), self.assertRaisesRegex(probe.Mismatch, "leaves fixture"):
                capture("generator", {"profile":"codex"}, project, self.root / "stage", {})
        self.assertEqual([p.name for p in outside.iterdir()], ["sentinel"])
        self.assertEqual((outside / "sentinel").read_text(), "preserved")

    def test_empty_or_failed_test_selection_cannot_confirm_a_candidate(self):
        for result, error in [("test result: ok. 0 passed;", RuntimeError), ("test result: FAILED", probe.Mismatch)]:
            proc = probe.subprocess.CompletedProcess([], 0, result)
            with patch.object(probe.subprocess, "run", return_value=proc), self.assertRaises(error):
                probe.replay("speckit", self.root)

    def test_incomplete_or_conflicting_offline_origin_is_a_mismatch_before_comparison(self):
        args = self.capture("copy")
        args.mode, args.fixture = "replay", args.dest
        args.fixture.mkdir()
        args.dest = None
        for field, value in [("profile", "unrecorded"), ("source", None), ("release", "latest")]:
            origin = {"format": "speckit", "release": "1.4.7", "profile": "codex", "source": self.source}
            origin[field] = value
            probe.json_file(args.fixture / "origin.json", origin)
            output = io.StringIO()
            with patch.object(probe, "replay", side_effect=AssertionError), redirect_stdout(output):
                self.assertEqual(probe.run(args), 1)
            receipt = json.loads(output.getvalue())
            self.assertEqual(receipt["result"], "mismatch")
            self.assertIn("origin.json", receipt["observations"][0]["detail"])

    def test_archive_roundtrip_keeps_canonical_relative_skill_links_modes_and_dotfiles(self):
        fixture = self.root / "2.3.0"
        skill = fixture / ".agents/skills/openspec/SKILL.md"
        skill.parent.mkdir(parents=True)
        skill.write_text("Router")
        skill.chmod(0o755)
        alias = fixture / ".claude/skills/openspec"
        alias.parent.mkdir(parents=True)
        alias.symlink_to("../../.agents/skills/openspec", target_is_directory=True)
        (self.root / "2.3.0.locks").mkdir()
        probe.json_file(self.root / "2.3.0.report.json", {"result":"matched","stage":"complete","observations":[]})
        (self.root / "unpublished-staging").mkdir()
        archive = self.root / "out.tar.gz"
        with redirect_stdout(io.StringIO()):
            artifact.finish(self.root, archive, "openspec", "2.3.0", "")
        unpacked = self.root / "unpacked"
        with tarfile.open(archive) as bundle:
            bundle.extractall(unpacked, filter="data")
        restored = unpacked / "2.3.0/.claude/skills/openspec"
        self.assertTrue(restored.is_symlink())
        self.assertEqual(restored.readlink(), Path("../../.agents/skills/openspec"))
        self.assertEqual((restored / "SKILL.md").read_text(), "Router")
        self.assertTrue((restored / "SKILL.md").stat().st_mode & 0o100)
        self.assertFalse((unpacked / "unpublished-staging").exists())

    def test_reviewed_profile_drift_requires_a_new_origin(self):
        checker = runpy.run_path(str(probe.ROOT / "scripts/compat/coverage.py"))
        rows = json.loads(checker["INDEX"].read_text())
        profile = next(row for row in rows if row["format"] == "speckit" and row["origin"] == "generated")
        profile["profile"] = "claude" if profile["profile"] == "codex" else "codex"
        with self.assertRaisesRegex(ValueError, "captured origin differs"):
            checker["checked_rows"](rows)

    def test_time_and_source_root_are_the_only_expected_variations(self):
        for number in (1, 2):
            project = self.root / str(number)
            normalized = probe.normalize({"root": {"path": str(project)}, "lastModified": str(number),
                                          "tasks": [{"sourcePath": str(project / "tasks.md"), "done": False}],
                                          "durationMs": number, "progress": {"total": 4}}, project)
            self.assertEqual(normalized, {"root":{"path":"."},"tasks":[{"sourcePath":"./tasks.md","done":False}],"progress":{"total":4}})


if __name__ == "__main__":
    unittest.main()
