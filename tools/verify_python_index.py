"""Compare exported Django structural-index records with Python's AST."""

import argparse
import ast
import csv
from collections import Counter
import json
from pathlib import Path
import subprocess
import sys
import unicodedata
import unittest


EXPECTED_DECLARATIONS = 11619
EXPORT_HEADER = ["path", "kind", "name", "start_byte", "end_byte",
                 "start_line", "end_line", "parent_start_byte"]


def declaration_name(name):
    return unicodedata.normalize("NFKC", name)


def ast_records(source, path):
    tree = ast.parse(source, filename=path)
    lines = source.encode("utf-8").splitlines(keepends=True)
    offsets = [0]
    for line in lines:
        offsets.append(offsets[-1] + len(line))
    rows = []

    def visit(node, parent):
        current_parent = parent
        if isinstance(node, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            start = offsets[node.lineno - 1] + node.col_offset
            end = offsets[node.end_lineno - 1] + node.end_col_offset
            name_start = offsets[node.lineno - 1] + node.col_offset
            encoded = node.name.encode("utf-8")
            line = source.splitlines(keepends=True)[node.lineno - 1].encode("utf-8")
            name_at = line.find(encoded, node.col_offset)
            if name_at < 0:
                raise ValueError(f"cannot locate declaration name in {path}:{node.lineno}")
            name_start += name_at - node.col_offset
            identity = len(rows)
            rows.append((type(node).__name__, declaration_name(node.name), name_start,
                         name_start + len(encoded), start, end,
                         node.lineno, node.end_lineno, parent))
            current_parent = identity
        for child in ast.iter_child_nodes(node):
            visit(child, current_parent)

    visit(tree, None)
    return rows


def exported_records(path):
    with path.open(newline="", encoding="utf-8") as stream:
        reader = csv.DictReader(stream, delimiter="\t")
        if reader.fieldnames != EXPORT_HEADER:
            raise ValueError(f"unexpected export header: {reader.fieldnames}")
        records = {}
        for row in reader:
            kind = {"1": "ClassDef", "2": "FunctionDef", "3": "AsyncFunctionDef"}.get(row["kind"], row["kind"])
            records.setdefault(row["path"], []).append((
                kind, declaration_name(row["name"]), int(row["start_byte"]),
                int(row["end_byte"]), int(row["start_line"]),
                int(row["end_line"]), None if row["parent_start_byte"] in ("NONE", "-1")
                else int(row["parent_start_byte"])))
    return records


def expected_by_file(files):
    expected = {}
    total = 0
    for relative, source in files:
        rows = ast_records(source, relative)
        expected[relative] = [(row[0], row[1], row[4], row[5], row[6], row[7],
                               None if row[8] is None else rows[row[8]][4]) for row in rows]
        total += len(rows)
    return expected, total


def record_difference(expected, actual):
    missing = list((Counter(expected) - Counter(actual)).elements())
    extra = list((Counter(actual) - Counter(expected)).elements())
    return {"missing": len(missing), "extra": len(extra),
            "expected_samples": missing[:3], "actual_samples": extra[:3]}


class RecordDifferenceTests(unittest.TestCase):
    record = ("FunctionDef", "f", 10, 20, 1, 2, None)

    def assert_rejects_one_field_change(self, changed):
        difference = record_difference([self.record], [changed])
        self.assertEqual((difference["missing"], difference["extra"]), (1, 1))
        self.assertEqual(difference["expected_samples"], [self.record])
        self.assertEqual(difference["actual_samples"], [changed])

    def test_same_count_wrong_span_is_not_parity(self):
        self.assert_rejects_one_field_change(self.record[:2] + (11,) + self.record[3:])

    def test_same_count_wrong_kind_is_not_parity(self):
        self.assert_rejects_one_field_change(("ClassDef",) + self.record[1:])

    def test_same_count_wrong_parent_is_not_parity(self):
        self.assert_rejects_one_field_change(self.record[:-1] + (0,))

    def test_unicode_names_use_exact_identity(self):
        unicode_record = ("FunctionDef", unicodedata.normalize("NFKC", "caf\u00e9"),
                          10, 15, 1, 2, None)
        self.assertEqual(record_difference([unicode_record], [unicode_record])["missing"], 0)
        self.assertEqual(record_difference([unicode_record], [unicode_record])["extra"], 0)

    def test_compatibility_names_use_python_nfkc_normalization(self):
        raw_name = "\uff2b"
        normalized = declaration_name(raw_name)
        self.assertEqual(normalized, "K")
        self.assertEqual(record_difference([("FunctionDef", "K", 10, 11, 1, 2, None)],
                                           [("FunctionDef", normalized, 10, 11, 1, 2, None)])[
                                               "missing"], 0)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=Path("artifacts/django-6.1.2"))
    parser.add_argument("--worker", default="target/release/examples/bench_python")
    parser.add_argument("--export", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if sys.version_info[:2] != (3, 14):
        parser.error("Python 3.14 is required for the reference AST")
    coverage = args.root / "asast-coverage.tsv"
    source_root = args.root / "source"
    coverage_rows = [row.split("\t") for row in coverage.read_text().splitlines()[1:]]
    names = [row[0] for row in coverage_rows]
    if len(names) != 907 or len(set(names)) != len(names):
        raise RuntimeError(f"expected 907 unique ordered source paths, found {len(names)}")
    files = [(name, (source_root / name).read_bytes().decode("utf-8")) for name in names]
    fingerprint = 0xCBF29CE484222325
    for name, fields in zip(names, coverage_rows):
        raw = (source_root / name).read_bytes()
        for byte in name.encode("utf-8") + b"\0" + raw + b"\0":
            fingerprint = ((fingerprint ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    shared = [(name, text) for (name, text), fields in zip(files, coverage_rows)
              if fields[1] == "clean" and bool(text)]
    expected, ast_total = expected_by_file(files)
    if ast_total != EXPECTED_DECLARATIONS:
        raise RuntimeError(f"reference declaration count changed: {ast_total} != {EXPECTED_DECLARATIONS}")
    export_path = args.export or args.root / "python-index-export.tsv"
    worker = subprocess.Popen([args.worker, str(source_root), str(coverage)],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, text=True)
    try:
        ready = worker.stdout.readline().strip().split("\t")
        expected_ready = ["ready", str(len(files)), str(sum(len(text.encode()) for _, text in files)),
                          str(len(shared)), str(sum(len(text.encode()) for _, text in shared)),
                          f"{fingerprint:016x}"]
        if ready != expected_ready:
            raise RuntimeError(f"worker corpus mismatch: {ready} != {expected_ready}")
        worker.stdin.write(f"export {export_path}\n")
        worker.stdin.flush()
        response = worker.stdout.readline().strip().split("\t")
        if len(response) != 2 or response[0] != "exported":
            raise RuntimeError(f"invalid export result: {response}")
        declared_count = int(response[1])
        actual = exported_records(export_path)
        differences = []
        for name in names:
            difference = record_difference(expected[name], actual.get(name, []))
            if difference["missing"] or difference["extra"]:
                differences.append({"path": name, **difference})
        unexpected = sorted(set(actual) - set(names))
        if unexpected:
            differences.append({"unexpected_paths": unexpected})
        actual_total = sum(map(len, actual.values()))
        if declared_count != actual_total or declared_count != EXPECTED_DECLARATIONS:
            differences.append({"exported_count": declared_count,
                                "actual_count": actual_total,
                                "expected_count": EXPECTED_DECLARATIONS})
        parity = not differences
        report = {"files": len(names), "ast_declarations": ast_total,
                  "index_declarations": actual_total,
                  "exact_declaration_parity": parity, "differences": differences[:20]}
        destination = args.output or args.root / "index-parity.json"
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps(report, separators=(",", ":")))
        if not parity:
            raise RuntimeError("structural index does not match the reference AST")
    finally:
        if worker.poll() is None:
            try:
                worker.stdin.write("quit\n")
                worker.stdin.flush()
                worker.wait(timeout=10)
            except (BrokenPipeError, subprocess.TimeoutExpired):
                worker.kill()
                worker.wait()
        if worker.returncode != 0:
            raise RuntimeError(f"index worker exited {worker.returncode}")


if __name__ == "__main__":
    main()
