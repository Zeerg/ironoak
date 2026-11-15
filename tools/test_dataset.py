"""Check dataset import and integrity without network access."""

import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location("dataset_tool", Path(__file__).with_name("dataset.py"))
dataset = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(dataset)


class DatasetTests(unittest.TestCase):
    COVERAGE = (
        "file\ta.py\t4\tunspecified\tclean\t\n"
        "file\tb.py\t4\tunspecified\tsyntax_error\t0\n"
        "summary\tvalid\t0\t0\t0\t0\t0\t0\t0\n"
        "summary\tinvalid\t0\t0\t0\t0\t0\t0\t0\n"
        "summary\tunspecified\t2\t8\t1\t4\t1\t0\t0\n"
    )

    def test_coverage_report_checks_every_row_and_byte(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "coverage.tsv"
            path.write_text(self.COVERAGE)
            rows, totals = dataset.coverage_report(path)
            self.assertEqual(rows, {"a.py": (4, "unspecified", "clean"),
                                    "b.py": (4, "unspecified", "syntax_error")})
            self.assertEqual(totals, {"files": 2, "bytes": 8, "clean_files": 1, "clean_bytes": 4,
                                      "syntax_errors": 1, "invalid_utf8": 0, "runtime_errors": 0})
            for text in ("", self.COVERAGE.split("summary")[0],
                         self.COVERAGE.replace("\t2\t8\t1\t4\t1\t0\t0", "\t2\t9\t1\t4\t1\t0\t0"),
                         "file\ta.py\t4\tunspecified\tclean\t\n" + self.COVERAGE):
                with self.subTest(text=text):
                    path.write_text(text)
                    with self.assertRaises(ValueError):
                        dataset.coverage_report(path)

    def test_coverage_gains_do_not_hide_a_regressed_file(self):
        baseline = {"a.py": (4, "unspecified", "clean"), "b.py": (8, "unspecified", "syntax_error")}
        current = {"a.py": (4, "unspecified", "syntax_error"), "b.py": (8, "unspecified", "clean")}
        with self.assertRaisesRegex(ValueError, "1 files, 4 bytes: a.py"):
            dataset.coverage_regressions(baseline, current)

    def test_coverage_runtime_failures_are_never_allowed(self):
        baseline = {"invalid.json": (2, "invalid", "syntax_error")}
        with self.assertRaisesRegex(ValueError, "runtime failure"):
            dataset.coverage_regressions(baseline, {"invalid.json": (2, "invalid", "runtime_error")})

    def test_coverage_baselines_reject_changed_selection_bytes_and_labels(self):
        baseline = {"a.py": (4, "unspecified", "clean")}
        for current in ({}, {"b.py": baseline["a.py"]}, {"a.py": (5, "unspecified", "clean")},
                        {"a.py": (4, "invalid", "clean")}):
            with self.subTest(current=current), self.assertRaises(ValueError):
                dataset.coverage_regressions(baseline, current)

    def test_coverage_conformance_gates_allow_only_correct_improvements(self):
        baseline = {"valid.py": (4, "valid", "syntax_error"), "invalid.json": (2, "invalid", "clean")}
        improved = {"valid.py": (4, "valid", "clean"), "invalid.json": (2, "invalid", "syntax_error")}
        dataset.coverage_regressions(baseline, improved)
        with self.assertRaisesRegex(ValueError, "invalid.json"):
            dataset.coverage_regressions(improved, baseline)

    def test_scan_checks_exact_inputs_even_when_totals_match(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "dataset/python"
            source.mkdir(parents=True)
            for name in ("a.py", "c.pyi"):
                (source / name).write_bytes(b"x=1\n")

            def run(command, stdout, **kwargs):
                stdout.write(self.COVERAGE)
                return subprocess.CompletedProcess(command, 0)

            with patch.object(dataset, "ROOT", root), patch.object(dataset, "DATASET", root / "dataset"), \
                    patch.object(dataset.subprocess, "run", side_effect=run):
                with self.assertRaisesRegex(ValueError, "every selected file and byte"):
                    dataset.scan(["python"], False, Path("unused"))
            manifest = (root / "dataset/reports/python-all.inputs.txt").read_text()
            self.assertEqual(manifest, "a.py\nc.pyi\n")

    def test_scan_applies_baselines_and_keeps_them_unchanged(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "dataset/python"
            source.mkdir(parents=True)
            for name in ("a.py", "b.py"):
                (source / name).write_bytes(b"x=1\n")
            baseline = root / "dataset/coverage/python-all.tsv"
            baseline.parent.mkdir()
            baseline.write_text(self.COVERAGE)

            def run(command, stdout, **kwargs):
                text = self.COVERAGE.replace("a.py", "swap.py").replace("b.py", "a.py").replace("swap.py", "b.py")
                stdout.write(text)
                return subprocess.CompletedProcess(command, 1)

            with patch.object(dataset, "ROOT", root), patch.object(dataset, "DATASET", root / "dataset"), \
                    patch.object(dataset.subprocess, "run", side_effect=run):
                with self.assertRaisesRegex(ValueError, "coverage regressed"):
                    dataset.scan(["python"], False, Path("unused"), Path("artifacts/reports"), Path("dataset/coverage"))
                with self.assertRaisesRegex(ValueError, "must not overwrite"):
                    dataset.scan(["python"], False, Path("unused"), Path("dataset/coverage"), Path("dataset/coverage"))
            self.assertEqual(baseline.read_text(), self.COVERAGE)

    def test_scan_runtime_errors_fail_without_a_baseline(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "python"
            source.mkdir()
            for name in ("a.py", "b.py"):
                (source / name).write_bytes(b"x=1\n")

            def run(command, stdout, **kwargs):
                text = self.COVERAGE.replace("syntax_error\t0", "runtime_error\t")
                stdout.write(text.replace("\t1\t0\t0\n", "\t0\t0\t1\n"))
                return subprocess.CompletedProcess(command, 0)

            with patch.object(dataset, "DATASET", root), patch.object(dataset.subprocess, "run", side_effect=run):
                with self.assertRaisesRegex(ValueError, "runtime failure"):
                    dataset.scan(["python"], False, Path("unused"))

    def test_relative_paths_reject_escape_and_symlinks(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for name in ("", "/absolute", "../escape", "a/../escape", "a/./b", "a//b", "a\\b"):
                with self.subTest(name=name), self.assertRaises(ValueError):
                    dataset.safe_path(root, name)
            (root / "link").symlink_to(root, target_is_directory=True)
            with self.assertRaises(ValueError):
                dataset.safe_path(root, "link/child")
            self.assertEqual(dataset.safe_path(root, "normal/file.py"), root / "normal/file.py")

    def test_upstream_outputs_are_not_excluded(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for name in ("rust/upstream/framework/examples/target/input.rs",
                         "rust/upstream/framework/examples/vendor/input.rs",
                         "rust/examples/app/target/output.rs",
                         "rust/examples/app/src/main.rs"):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("fn main() {}\n")
            with patch.object(dataset, "DATASET", root):
                paths = {entry["path"] for entry in dataset.records(root)}
            self.assertEqual(len(paths), 3)
            self.assertIn("rust/upstream/framework/examples/target/input.rs", paths)
            self.assertNotIn("rust/examples/app/target/output.rs", paths)

    def test_records_detect_changed_bytes_and_executable_mode(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            path = root / "source.py"
            path.write_bytes(b"one\n")
            before = dataset.records(root)
            self.assertEqual(before[0]["bytes"], 4)
            path.write_bytes(b"two\n")
            self.assertNotEqual(dataset.digest(before), dataset.digest(dataset.records(root)))
            before = dataset.records(root)
            path.chmod(0o755)
            self.assertNotEqual(dataset.digest(before), dataset.digest(dataset.records(root)))

    def test_directory_read_errors_stop_inventory(self):
        with tempfile.TemporaryDirectory() as temporary:
            with patch.object(dataset.os, "scandir", side_effect=PermissionError("injected read failure")):
                with self.assertRaises(PermissionError):
                    dataset.records(Path(temporary))

    def test_git_snapshot_keeps_export_ignored_files_and_binary_bytes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            repository = root / "repository"
            repository.mkdir()
            dataset.git(repository, "init", "--quiet")
            (repository / ".gitattributes").write_text("hidden.py export-ignore\n")
            (repository / "hidden.py").write_bytes(b"value = 42\n")
            (repository / "binary.dat").write_bytes(b"\x00\xff\r\n")
            (repository / "run.sh").write_text("#!/bin/sh\nexit 0\n")
            (repository / "run.sh").chmod(0o755)
            (repository / "outside").symlink_to("../../outside.txt")
            dataset.git(repository, "add", ".")
            dataset.git(repository, "-c", "user.name=Dataset Test", "-c", "user.email=test@example.invalid",
                        "commit", "--quiet", "-m", "fixture")
            revision = dataset.git(repository, "rev-parse", "HEAD", stdout=subprocess.PIPE).stdout.decode().strip()
            destination = root / "snapshot"
            destination.mkdir()
            skipped = dataset.snapshot(repository, revision, destination)
            self.assertEqual((destination / "hidden.py").read_bytes(), b"value = 42\n")
            self.assertEqual((destination / "binary.dat").read_bytes(), b"\x00\xff\r\n")
            self.assertTrue((destination / "run.sh").stat().st_mode & 0o111)
            self.assertFalse((destination / "outside").exists())
            self.assertEqual(skipped[0]["kind"], "symlink")
            self.assertEqual(skipped[0]["target"], "../../outside.txt")
            self.assertEqual(len(dataset.records(destination)), 4)

    def test_config_rejects_duplicate_project_ids(self):
        project = {"id": "sample", "language": "python", "repository": "https://github.com/example/sample.git", "ref": "v1"}
        with patch.object(dataset, "read_json", return_value={"schema_version": 1, "projects": [project, project]}):
            with self.assertRaisesRegex(ValueError, "duplicate"):
                dataset.config()

    def test_verify_detects_upstream_and_authored_source_changes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "python/upstream/sample"
            source.mkdir(parents=True)
            (source / "app.py").write_text("value = 1\n")
            project = {"id": "sample", "language": "python", "kind": "framework",
                       "repository": "https://github.com/expected/repository.git", "revision": "a" * 40}
            contents = dataset.records(source)
            lock = {"schema_version": 1, "projects": [{"id": "sample", "path": "python/upstream/sample",
                    "source_signature": dataset.source_signature(project), "tree_sha256": dataset.digest(contents)}]}
            dataset.write_json(root / "sources.lock.json", lock)
            with patch.object(dataset, "DATASET", root), patch.object(dataset, "config", return_value=[project]):
                dataset.write_json(root / "manifest.json", dataset.inventory())
                dataset.verify()
                (source / "app.py").write_text("value = 2\n")
                with self.assertRaisesRegex(ValueError, "upstream source changed"):
                    dataset.verify()
                (source / "app.py").write_text("value = 1\n")
                example = root / "python/examples/new.py"
                example.parent.mkdir(parents=True)
                example.write_text("value = 3\n")
                with self.assertRaisesRegex(ValueError, "differs from manifest"):
                    dataset.verify()

    def test_metadata_writes_are_complete_json(self):
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "lock.json"
            dataset.write_json(path, {"revision": "a" * 40})
            self.assertEqual(dataset.read_json(path), {"revision": "a" * 40})
            self.assertEqual(list(path.parent.iterdir()), [path])

    def test_scan_rejects_report_symlinks_before_writing(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary) / "dataset"
            source = root / "python/examples/input.py"
            source.parent.mkdir(parents=True)
            source.write_text("value = 1\n")
            report_root = root / "reports"
            report_root.mkdir()
            sentinel = Path(temporary) / "notes.txt"
            sentinel.write_text("preserve these notes\n")
            for name in ("python-all.tsv", "python-all.inputs.txt"):
                link = report_root / name
                link.symlink_to(sentinel)
                with patch.object(dataset, "DATASET", root), patch.object(dataset.subprocess, "run") as run:
                    with self.assertRaises(ValueError):
                        dataset.scan(["python"], False, Path("unused"))
                    run.assert_not_called()
                self.assertEqual(sentinel.read_text(), "preserve these notes\n")
                link.unlink()

    def test_fetch_rejects_wrong_cache_origin_before_network_access(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "dataset"
            source.mkdir()
            cache = root / "artifacts/dataset-sources/sample"
            cache.mkdir(parents=True)
            dataset.git(cache, "init", "--quiet")
            dataset.git(cache, "remote", "add", "origin", "https://github.com/wrong/repository.git")
            project = {"id": "sample", "language": "python", "kind": "framework",
                       "repository": "https://github.com/expected/repository.git", "ref": "v1"}
            with patch.object(dataset, "ROOT", root), patch.object(dataset, "DATASET", source), \
                    patch.object(dataset, "config", return_value=[project]):
                with self.assertRaisesRegex(ValueError, "cache origin"):
                    dataset.fetch([])
            self.assertFalse((source / "sources.lock.json").exists())

    def test_lock_write_failure_does_not_publish_an_unlocked_source(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = root / "dataset"
            source.mkdir()
            (root / "repository").mkdir()
            project = {"id": "sample", "language": "python", "kind": "framework", "local": "repository",
                       "repository": "https://github.com/expected/repository.git", "revision": "a" * 40}

            def snapshot(repository, revision, destination):
                (destination / "LICENSE").write_text("test license\n")
                (destination / "app.py").write_text("value = 1\n")
                return []

            with patch.object(dataset, "ROOT", root), patch.object(dataset, "DATASET", source), \
                    patch.object(dataset, "config", return_value=[project]), \
                    patch.object(dataset, "git", return_value=subprocess.CompletedProcess([], 0)), \
                    patch.object(dataset, "snapshot", side_effect=snapshot):
                with patch.object(dataset, "write_json", side_effect=OSError("injected write failure")):
                    with self.assertRaises(OSError):
                        dataset.fetch([])
                self.assertFalse((source / "python/upstream/sample").exists())
                dataset.fetch([])
                self.assertTrue((source / "python/upstream/sample/app.py").is_file())
                self.assertEqual(dataset.read_json(source / "sources.lock.json")["projects"][0]["files"], 2)


if __name__ == "__main__":
    unittest.main()
