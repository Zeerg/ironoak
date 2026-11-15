#!/usr/bin/env python3
"""Validate complete parser comparisons and report file and byte coverage."""

import argparse
import csv
import json
from pathlib import Path

from dataset import safe_path


COLUMNS = (
    "path", "bytes", "asast_status", "asast_errors", "asast_first_error", "asast_nodes",
    "tree_sitter_status", "tree_sitter_first_error", "tree_sitter_errors",
    "tree_sitter_missing", "tree_sitter_nodes", "tree_sitter_grammar", "tree_sitter_version",
)
STATUSES = {"clean", "rejected", "invalid_utf8", "read_error", "runtime_error", "unsupported"}
FAILURES = {"read_error", "runtime_error"}


def validate(path, root, manifest):
    if root.is_symlink() or not root.is_dir():
        raise ValueError("source root must be a regular directory")
    selected = {}
    for name in manifest.read_text(encoding="utf-8").splitlines():
        if not name:
            continue
        if name in selected or any(character in name for character in "\t\r\n"):
            raise ValueError(f"duplicate or invalid input path: {name}")
        target = safe_path(root, name)
        if not target.is_file():
            raise ValueError(f"input is not a regular file: {name}")
        selected[name] = target.stat().st_size
    if not selected:
        raise ValueError("manifest has no inputs")

    rows = {}
    lines = (line for line in path.read_text(encoding="utf-8").splitlines()
             if line and not line.startswith("#"))
    reader = csv.reader(lines, delimiter="\t", strict=True)
    if tuple(next(reader, ())) != COLUMNS:
        raise ValueError("invalid parity report header")
    for fields in reader:
        if len(fields) != len(COLUMNS):
            raise ValueError("truncated or extra parity report columns")
        row = dict(zip(COLUMNS, fields, strict=True))
        name = row["path"]
        if name in rows or name not in selected:
            raise ValueError(f"duplicate or unexpected report path: {name}")
        for key in ("bytes", "asast_errors", "asast_nodes", "tree_sitter_errors",
                    "tree_sitter_missing", "tree_sitter_nodes"):
            row[key] = int(row[key])
            if row[key] < 0:
                raise ValueError(f"negative report count: {name}: {key}")
        if row["bytes"] != selected[name]:
            raise ValueError(f"selected input bytes differ: {name}")
        if not row["tree_sitter_grammar"] or not row["tree_sitter_version"]:
            raise ValueError(f"missing reference identity: {name}")
        for prefix in ("asast", "tree_sitter"):
            status = row[f"{prefix}_status"]
            if status not in STATUSES:
                raise ValueError(f"invalid parser status: {name}: {status}")
            error = row[f"{prefix}_first_error"]
            if error and not 0 <= int(error) <= row["bytes"]:
                raise ValueError(f"error byte outside input: {name}")
            errors = row[f"{prefix}_errors"]
            missing = row.get(f"{prefix}_missing", 0)
            if status == "clean" and (errors or missing or error):
                raise ValueError(f"clean row contains diagnostics: {name}")
            if status in ("clean", "rejected") and not row[f"{prefix}_nodes"]:
                raise ValueError(f"parsed row has no tree: {name}")
        rows[name] = row
    if rows.keys() != selected.keys():
        missing = sorted(selected.keys() - rows.keys())
        raise ValueError(f"report omits selected files: {', '.join(missing[:8])}")

    totals = {"files": len(rows), "bytes": sum(selected.values())}
    for prefix in ("asast", "tree_sitter"):
        for status in sorted(STATUSES):
            group = [row for row in rows.values() if row[f"{prefix}_status"] == status]
            totals[f"{prefix}_{status}_files"] = len(group)
            totals[f"{prefix}_{status}_bytes"] = sum(row["bytes"] for row in group)
    gaps = [name for name, row in rows.items()
            if row["tree_sitter_status"] == "clean" and row["asast_status"] != "clean"]
    totals["missing_files"] = len(gaps)
    totals["missing_bytes"] = sum(rows[name]["bytes"] for name in gaps)
    totals["missing_examples"] = gaps[:8]
    totals["runtime_failures"] = sum(
        any(row[f"{prefix}_status"] in FAILURES for prefix in ("asast", "tree_sitter"))
        for row in rows.values())
    return rows, totals


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("root", type=Path)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--require-parity", action="store_true")
    args = parser.parse_args()
    _, totals = validate(args.report, args.root, args.manifest)
    print(json.dumps(totals, sort_keys=True))
    if totals["runtime_failures"]:
        raise ValueError("comparison contains runtime or input-read failures")
    if args.require_parity and (totals["missing_files"] or totals["asast_unsupported_files"]):
        raise ValueError("Tree-sitter grammar parity is not reached")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, csv.Error) as error:
        raise SystemExit(str(error)) from error
