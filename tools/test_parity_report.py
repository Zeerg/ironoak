import csv
from pathlib import Path
import tempfile
import unittest

import parity_report


class ParityReportTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.source = self.root / "source"
        self.source.mkdir()
        (self.source / "first.rs").write_bytes(b"one")
        (self.source / "second.rs").write_bytes(b"second")
        self.manifest = self.root / "inputs.txt"
        self.manifest.write_text("first.rs\nsecond.rs\n", encoding="utf-8")
        self.report = self.root / "report.tsv"

    def write_report(self, statuses=("clean", "rejected")):
        with self.report.open("w", encoding="utf-8", newline="") as handle:
            writer = csv.writer(handle, delimiter="\t")
            writer.writerow(parity_report.COLUMNS)
            for name, size, status in zip(("first.rs", "second.rs"), (3, 6), statuses, strict=True):
                writer.writerow([name, size, status, int(status == "rejected"),
                                 "0" if status == "rejected" else "", 2,
                                 "clean", "", 0, 0, 2, "rust", "0.24.2"])

    def test_full_file_and_byte_totals_expose_each_gap(self):
        self.write_report()
        rows, totals = parity_report.validate(self.report, self.source, self.manifest)
        self.assertEqual(len(rows), 2)
        self.assertEqual((totals["files"], totals["bytes"]), (2, 9))
        self.assertEqual((totals["asast_clean_files"], totals["asast_clean_bytes"]), (1, 3))
        self.assertEqual((totals["tree_sitter_clean_files"], totals["tree_sitter_clean_bytes"]), (2, 9))
        self.assertEqual((totals["missing_files"], totals["missing_bytes"]), (1, 6))
        self.assertEqual(totals["missing_examples"], ["second.rs"])

    def test_swapped_clean_file_does_not_hide_a_gap(self):
        self.write_report(("rejected", "clean"))
        _, totals = parity_report.validate(self.report, self.source, self.manifest)
        self.assertEqual(totals["missing_examples"], ["first.rs"])
        self.assertEqual(totals["missing_bytes"], 3)

    def test_report_requires_every_selected_path_and_byte(self):
        self.write_report()
        original = self.report.read_text(encoding="utf-8")
        for changed in ("\n".join(original.splitlines()[:-1]) + "\n",
                        original + original.splitlines()[1] + "\n",
                        original.replace("first.rs\t3\t", "first.rs\t4\t"),
                        original.replace("second.rs", "other.rs")):
            self.report.write_text(changed, encoding="utf-8")
            with self.assertRaises(ValueError):
                parity_report.validate(self.report, self.source, self.manifest)

    def test_manifest_rejects_aliases_duplicates_and_symlinks(self):
        self.write_report()
        for content in ("first.rs\nfirst.rs\n", "../first.rs\n", "a//b\n", "a/./b\n"):
            self.manifest.write_text(content, encoding="utf-8")
            with self.assertRaises(ValueError):
                parity_report.validate(self.report, self.source, self.manifest)
        (self.source / "link.rs").symlink_to(self.source / "first.rs")
        self.manifest.write_text("link.rs\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            parity_report.validate(self.report, self.source, self.manifest)

    def test_invalid_status_counts_and_clean_diagnostics_are_rejected(self):
        self.write_report()
        original = self.report.read_text(encoding="utf-8")
        for changed in (original.replace("clean\t0\t\t2", "clean\t1\t0\t2", 1),
                        original.replace("clean\t0\t\t2", "mystery\t0\t\t2", 1),
                        original.replace("rejected\t1\t0\t2", "rejected\t1\t99\t2"),
                        original.replace("first.rs\t3", "first.rs\t-3")):
            self.report.write_text(changed, encoding="utf-8")
            with self.assertRaises(ValueError):
                parity_report.validate(self.report, self.source, self.manifest)

    def test_runtime_failure_remains_distinct_from_syntax(self):
        self.write_report(("clean", "runtime_error"))
        _, totals = parity_report.validate(self.report, self.source, self.manifest)
        self.assertEqual(totals["runtime_failures"], 1)
        self.assertEqual(totals["asast_runtime_error_files"], 1)
        self.assertEqual(totals["asast_rejected_files"], 0)


if __name__ == "__main__":
    unittest.main()
