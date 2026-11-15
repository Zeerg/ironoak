#!/usr/bin/env python3
"""Import pinned source, verify its bytes, and scan the golden dataset."""

import argparse
import csv
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parent.parent
DATASET = ROOT / "dataset"
LANGUAGES = {
    "python": ("py", "pyi"),
    "javascript": ("js", "jsx", "mjs", "cjs"),
    "go": ("go",),
    "rust": ("rs",),
    "typescript": ("ts", "tsx", "mts", "cts"),
    "java": ("java",),
    "cpp": ("cpp", "cc", "cxx", "hpp", "hh", "hxx", "h"),
    "csharp": ("cs",),
    "php": ("php",),
    "c": ("c", "h"),
    "bash": ("sh", "bash"),
    "html": ("html", "htm"),
    "sql": ("sql",),
    "json": ("json",),
    "toml": ("toml",),
}
OUTPUT_DIRS = {".venv", "__pycache__", ".pytest_cache", "node_modules", "vendor", "target", "dist", ".phpunit.cache"}
GENERATED = {"manifest.json", "sources.lock.json"}
COVERAGE_COUNTS = ("files", "bytes", "clean_files", "clean_bytes", "syntax_errors", "invalid_utf8", "runtime_errors")


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode()


def digest(value):
    return hashlib.sha256(canonical(value)).hexdigest()


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path, value):
    with tempfile.TemporaryDirectory(prefix=".dataset-", dir=path.parent) as temporary:
        staged = Path(temporary) / path.name
        staged.write_text(json.dumps(value, indent=2, ensure_ascii=True) + "\n", encoding="utf-8")
        staged.replace(path)


def safe_path(root, relative):
    parts = PurePosixPath(relative)
    if not relative or parts.is_absolute() or any(p in ("", ".", "..") for p in relative.split("/")) or "\\" in relative:
        raise ValueError(f"unsafe relative path: {relative!r}")
    target = root.joinpath(*parts.parts)
    if not target.resolve().is_relative_to(root.resolve()):
        raise ValueError(f"path leaves dataset: {relative!r}")
    current = root
    for part in parts.parts:
        current = current / part
        if current.is_symlink():
            raise ValueError(f"symlink in destination: {current}")
    return target


def files(root):
    def on_error(error):
        raise error

    for directory, directories, names in os.walk(root, followlinks=False, onerror=on_error):
        directory = Path(directory)
        relative = directory.relative_to(root)
        authored = root == DATASET and len(relative.parts) >= 2 and relative.parts[1] == "examples"
        for name in directories[:]:
            path = directory / name
            if path.is_symlink():
                raise ValueError(f"unexpected symlink: {path}")
            if authored and name in OUTPUT_DIRS:
                directories.remove(name)
            elif root == DATASET and relative == Path(".") and name in ("reports", ".cache"):
                directories.remove(name)
        for name in sorted(names):
            path = directory / name
            if path.is_symlink():
                raise ValueError(f"unexpected symlink: {path}")
            if root == DATASET and relative == Path(".") and name in GENERATED:
                continue
            if authored and (name.endswith(".pyc") or name == ".coverage"):
                continue
            if path.is_file():
                yield path


def records(root):
    result = []
    for path in files(root):
        with path.open("rb") as handle:
            sha = hashlib.file_digest(handle, "sha256").hexdigest()
        result.append({"path": path.relative_to(root).as_posix(), "bytes": path.stat().st_size,
                       "executable": bool(path.stat().st_mode & 0o111), "sha256": sha})
    return sorted(result, key=lambda item: item["path"])


def config():
    source = read_json(DATASET / "sources.json")
    if source.get("schema_version") != 1:
        raise ValueError("unsupported sources schema")
    seen = set()
    for project in source["projects"]:
        if project["language"] not in LANGUAGES or not re.fullmatch(r"[a-z0-9][a-z0-9-]*", project["id"]):
            raise ValueError("invalid project identity")
        if project["id"] in seen:
            raise ValueError(f"duplicate project: {project['id']}")
        seen.add(project["id"])
        if not project["repository"].startswith("https://github.com/"):
            raise ValueError("only explicit HTTPS GitHub sources are supported")
        if "revision" in project and not re.fullmatch(r"[0-9a-f]{40}", project["revision"]):
            raise ValueError("revision must be a full commit ID")
        if not project.get("revision") and not project.get("ref"):
            raise ValueError("project needs a revision or initial ref")
    return source["projects"]


def git(repository, *args, **kwargs):
    kwargs.setdefault("check", True)
    return subprocess.run(["git", "--no-replace-objects", "-C", str(repository), *args], **kwargs)


def snapshot(repository, revision, destination):
    tree = git(repository, "ls-tree", "-r", "-z", "--full-tree", revision, stdout=subprocess.PIPE).stdout
    entries = []
    for row in tree.split(b"\0"):
        if row:
            info, raw_path = row.split(b"\t", 1)
            mode, kind, oid = info.decode("ascii").split()
            path = raw_path.decode("utf-8")
            safe_path(destination, path)
            entries.append((mode, kind, oid, path))
    skipped = []
    process = subprocess.Popen(["git", "--no-replace-objects", "-C", str(repository), "cat-file", "--batch"],
                               stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    try:
        for mode, kind, oid, name in entries:
            if kind != "blob":
                skipped.append({"path": name, "kind": kind, "object": oid})
                continue
            process.stdin.write((oid + "\n").encode("ascii"))
            process.stdin.flush()
            header = process.stdout.readline().decode("ascii").split()
            if len(header) != 3 or header[0] != oid or header[1] != "blob":
                raise ValueError(f"invalid Git blob response: {name}")
            size = int(header[2])
            if mode == "120000":
                target = process.stdout.read(size)
                skipped.append({"path": name, "kind": "symlink", "target": target.decode("utf-8"), "object": oid})
            elif mode in ("100644", "100755"):
                target = safe_path(destination, name)
                target.parent.mkdir(parents=True, exist_ok=True)
                with target.open("xb") as handle:
                    remaining = size
                    while remaining:
                        chunk = process.stdout.read(min(remaining, 1024 * 1024))
                        if not chunk:
                            raise ValueError(f"truncated Git blob: {name}")
                        handle.write(chunk)
                        remaining -= len(chunk)
                target.chmod(0o755 if mode == "100755" else 0o644)
            else:
                raise ValueError(f"unsupported Git mode: {mode}")
            if process.stdout.read(1) != b"\n":
                raise ValueError(f"invalid Git blob delimiter: {name}")
        process.stdin.close()
        if process.wait(timeout=30):
            raise ValueError("Git blob reader failed")
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        process.stdout.close()
    return skipped


def source_signature(project):
    return digest({key: value for key, value in project.items() if key != "local"})


def fetch(selected):
    projects = config()
    if set(selected) - {project["id"] for project in projects}:
        raise ValueError("unknown source project")
    lock_path = DATASET / "sources.lock.json"
    lock = read_json(lock_path) if lock_path.exists() else {"schema_version": 1, "projects": []}
    locked = {entry["id"]: entry for entry in lock["projects"]}
    for project in projects:
        name = project["id"]
        if selected and name not in selected:
            continue
        destination = safe_path(DATASET, f"{project['language']}/upstream/{name}")
        previous = locked.get(name)
        if previous and previous["source_signature"] != source_signature(project):
            raise ValueError(f"source configuration changed: {name}; review its lock before updating")
        if destination.exists():
            if not previous or digest(records(destination)) != previous["tree_sha256"]:
                raise ValueError(f"existing source differs from its lock: {name}")
            print(f"verified existing source: {name}", flush=True)
            continue
        revision = previous["revision"] if previous else project.get("revision")
        local = safe_path(ROOT, project["local"]) if project.get("local") else None
        if local and revision:
            probe = git(local, "cat-file", "-e", revision + "^{commit}", check=False, stderr=subprocess.DEVNULL) if local.exists() else None
        else:
            probe = None
        if probe is None or probe.returncode:
            local = safe_path(ROOT, f"artifacts/dataset-sources/{name}")
            if not local.exists():
                local.parent.mkdir(parents=True, exist_ok=True)
                args = ["git", "clone", "--no-checkout", "--depth", "1"]
                if project.get("ref") and not revision:
                    args += ["--branch", project["ref"]]
                subprocess.run([*args, project["repository"], str(local)], check=True)
            origin = git(local, "remote", "get-url", "origin", stdout=subprocess.PIPE).stdout.decode().strip()
            if origin != project["repository"]:
                raise ValueError(f"cache origin differs from configured repository: {name}")
            git(local, "fetch", "--depth", "1", "origin", revision or project["ref"])
            revision = git(local, "rev-parse", "FETCH_HEAD", stdout=subprocess.PIPE).stdout.decode().strip()
        if not re.fullmatch(r"[0-9a-f]{40}", revision):
            raise ValueError(f"invalid resolved commit: {name}")
        destination.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=f".{name}-", dir=destination.parent) as temporary:
            staged = Path(temporary) / "source"
            staged.mkdir()
            skipped = snapshot(local, revision, staged)
            contents = records(staged)
            licenses = [entry["path"] for entry in contents if any(
                Path(entry["path"]).name.upper().startswith(prefix) for prefix in ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT"))]
            if not licenses:
                raise ValueError(f"missing upstream license: {name}")
            entry = {"id": name, "language": project["language"], "kind": project["kind"],
                     "repository": project["repository"], "revision": revision,
                     "path": destination.relative_to(DATASET).as_posix(),
                     "source_signature": source_signature(project), "files": len(contents),
                     "bytes": sum(item["bytes"] for item in contents), "tree_sha256": digest(contents),
                     "licenses": licenses, "non_regular_entries": skipped}
            locked[name] = entry
            lock["projects"] = [locked[item["id"]] for item in projects if item["id"] in locked]
            # A saved pin can be fetched again if publication is interrupted.
            write_json(lock_path, lock)
            staged.rename(destination)
        print(f"imported {name}: {entry['files']} files, {entry['bytes']} bytes, {revision}", flush=True)


def inventory():
    result = records(DATASET)
    groups = {}
    for entry in result:
        parts = PurePosixPath(entry["path"]).parts
        if len(parts) >= 3 and parts[0] in LANGUAGES and parts[1] in ("examples", "upstream"):
            group = f"{parts[0]}/{parts[1]}"
        else:
            group = "metadata"
        total = groups.setdefault(group, {"files": 0, "bytes": 0})
        total["files"] += 1
        total["bytes"] += entry["bytes"]
    return {"schema_version": 1, "sources_lock_sha256": digest(read_json(DATASET / "sources.lock.json")),
            "files": len(result), "bytes": sum(item["bytes"] for item in result),
            "groups": dict(sorted(groups.items())), "entries": result}


def verify():
    projects = config()
    locked = read_json(DATASET / "sources.lock.json")
    if {item["id"] for item in projects} != {item["id"] for item in locked["projects"]}:
        raise ValueError("source lock does not contain every configured project")
    for project, entry in zip(projects, locked["projects"], strict=True):
        if project["id"] != entry["id"] or entry["source_signature"] != source_signature(project):
            raise ValueError("source lock configuration mismatch")
        contents = records(safe_path(DATASET, entry["path"]))
        if digest(contents) != entry["tree_sha256"]:
            raise ValueError(f"upstream source changed: {project['id']}")
    expected = read_json(DATASET / "manifest.json")
    actual = inventory()
    if actual != expected:
        old = {item["path"]: item for item in expected["entries"]}
        new = {item["path"]: item for item in actual["entries"]}
        changed = sorted(path for path in old.keys() | new.keys() if old.get(path) != new.get(path))
        raise ValueError(f"dataset differs from manifest: {', '.join(changed[:12]) or 'metadata changed'}")
    print(f"verified {actual['files']} files, {actual['bytes']} bytes, {len(projects)} pinned sources")


def coverage_report(path):
    rows = {}
    counts = {label: dict.fromkeys(COVERAGE_COUNTS, 0) for label in ("valid", "invalid", "unspecified")}
    summaries = {}
    for fields in csv.reader(path.read_text(encoding="utf-8").splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE):
        if not fields or fields[0].startswith("#"):
            continue
        if fields[0] == "file" and len(fields) == 6:
            _, name, size, expected, result, error = fields
            size = int(size)
            if (name in rows or not name or size < 0 or expected not in counts
                    or result not in ("clean", "syntax_error", "invalid_utf8", "runtime_error")):
                raise ValueError(f"invalid coverage row: {path}: {name}")
            if error and not 0 <= int(error) <= size:
                raise ValueError(f"invalid error byte: {path}: {name}")
            rows[name] = (size, expected, result)
            count = counts[expected]
            count["files"] += 1
            count["bytes"] += size
            if result == "clean":
                count["clean_files"] += 1
                count["clean_bytes"] += size
            else:
                count[{"syntax_error": "syntax_errors", "invalid_utf8": "invalid_utf8",
                       "runtime_error": "runtime_errors"}[result]] += 1
        elif fields[0] == "summary" and len(fields) == len(COVERAGE_COUNTS) + 2:
            label = fields[1]
            if label not in counts or label in summaries:
                raise ValueError(f"invalid coverage summary: {path}")
            summaries[label] = dict(zip(COVERAGE_COUNTS, map(int, fields[2:]), strict=True))
        else:
            raise ValueError(f"invalid coverage report: {path}")
    if not rows or summaries != counts:
        raise ValueError(f"coverage rows and summaries differ: {path}")
    return rows, {key: sum(count[key] for count in counts.values()) for key in COVERAGE_COUNTS}


def coverage_regressions(baseline, current):
    if any(row[2] == "runtime_error" for row in current.values()):
        raise ValueError("coverage report contains a runtime failure")
    if baseline.keys() != current.keys():
        changed = sorted(baseline.keys() ^ current.keys())
        raise ValueError(f"coverage input paths changed: {', '.join(changed[:8])}")
    failures = []
    for name, (size, expected, result) in baseline.items():
        new_size, new_expected, new_result = current[name]
        if (size, expected) != (new_size, new_expected):
            raise ValueError(f"coverage input bytes or expectation changed: {name}")
        if expected == "invalid":
            # Rejecting a previously accepted invalid fixture is an improvement.
            regressed = result != "clean" and new_result == "clean"
        else:
            regressed = result == "clean" and new_result != "clean"
        if regressed:
            failures.append(name)
    if failures:
        lost_bytes = sum(baseline[name][0] for name in failures)
        raise ValueError(f"coverage regressed in {len(failures)} files, {lost_bytes} bytes: "
                         f"{', '.join(failures[:8])}")


def scan(languages, examples_only, binary, report_dir=None, baseline_dir=None):
    report_root = safe_path(ROOT, str(report_dir)) if report_dir is not None else safe_path(DATASET, "reports")
    baseline_root = safe_path(ROOT, str(baseline_dir)) if baseline_dir is not None else None
    if baseline_root is not None and report_root == baseline_root:
        raise ValueError("coverage reports must not overwrite their baselines")
    report_root.mkdir(parents=True, exist_ok=True)
    failed = False
    all_files = list(files(DATASET))
    for language in languages or LANGUAGES:
        if language not in LANGUAGES:
            raise ValueError(f"unknown language: {language}")
        source = DATASET / language
        if examples_only:
            source /= "examples"
        inputs = sorted(path.relative_to(source).as_posix() for path in all_files
                        if path.is_relative_to(source) and path.suffix.lstrip(".") in LANGUAGES[language])
        label = f"{language}-{'examples' if examples_only else 'all'}"
        report = safe_path(report_root, f"{label}.tsv")
        manifest = safe_path(report_root, f"{label}.inputs.txt")
        baseline = coverage_report(safe_path(baseline_root, f"{label}.tsv"))[0] if baseline_root is not None else None
        manifest.write_text("\n".join(inputs) + "\n", encoding="utf-8")
        with report.open("w", encoding="utf-8") as output:
            result = subprocess.run([str(binary), language, str(source), str(manifest),
                                     "--extensions=" + ",".join(LANGUAGES[language])],
                                    stdout=output, check=False, timeout=600)
        rows, totals = coverage_report(report)
        selected = {name: (source / name).stat().st_size for name in inputs}
        if selected != {name: row[0] for name, row in rows.items()}:
            raise ValueError(f"coverage report does not contain every selected file and byte: {language}")
        if not inputs or result.returncode not in (0, 1) or totals["runtime_errors"]:
            failed = True
        if baseline is not None:
            coverage_regressions(baseline, rows)
        # Invalid conformance fixtures and unsupported valid syntax remain in reports.
        print(language, json.dumps(totals, sort_keys=True), f"scanner_exit={result.returncode}", flush=True)
    if failed:
        raise ValueError("a dataset scan had no inputs or a runtime failure")


def check(selected, install):
    checks = read_json(DATASET / "checks.json")["checks"]
    if set(selected) - {item["id"] for item in checks}:
        raise ValueError("unknown native check")
    report_root = safe_path(DATASET, "reports")
    report_root.mkdir(exist_ok=True)
    results = []
    for item in checks:
        if selected and item["id"] not in selected:
            continue
        if not re.fullmatch(r"[a-z0-9-]+", item["id"]):
            raise ValueError("invalid check identity")
        commands = (item["setup"] if install else []) + item["commands"]
        for index, command in enumerate(commands):
            log = safe_path(DATASET, f"reports/native-{item['id']}-{index + 1}.log")
            with log.open("w", encoding="utf-8") as output:
                result = subprocess.run(command, cwd=ROOT, stdout=output, stderr=subprocess.STDOUT,
                                        check=False, timeout=600)
            results.append({"check": item["id"], "command": command, "exit": result.returncode,
                            "log": log.relative_to(DATASET).as_posix()})
            print(f"{item['id']} {index + 1}/{len(commands)} exit={result.returncode}", flush=True)
            if result.returncode:
                break
    write_json(safe_path(DATASET, "reports/native.json"), {"commands": results})
    if any(item["exit"] for item in results):
        raise ValueError("native checks failed; see dataset/reports/native.json")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest="command", required=True)
    actions.add_parser("fetch").add_argument("projects", nargs="*")
    actions.add_parser("lock")
    actions.add_parser("verify")
    native = actions.add_parser("check")
    native.add_argument("checks", nargs="*")
    native.add_argument("--install", action="store_true", help="install locked example dependencies first")
    scanner = actions.add_parser("scan")
    scanner.add_argument("languages", nargs="*")
    scanner.add_argument("--examples-only", action="store_true")
    scanner.add_argument("--binary", type=Path, default=ROOT / "target/release/examples/grammar_coverage")
    scanner.add_argument("--report-dir", type=Path, help="workspace-relative output directory")
    scanner.add_argument("--baseline-dir", type=Path, help="workspace-relative full-corpus regression baselines")
    comparison = actions.add_parser("compare", help="check complete coverage reports for regressions")
    comparison.add_argument("baseline", type=Path)
    comparison.add_argument("report", type=Path)
    args = parser.parse_args()
    if args.command == "fetch":
        fetch(args.projects)
    elif args.command == "lock":
        result = inventory()
        write_json(DATASET / "manifest.json", result)
        print(f"locked {result['files']} files, {result['bytes']} bytes")
    elif args.command == "verify":
        verify()
    elif args.command == "check":
        check(args.checks, args.install)
    elif args.command == "compare":
        before = coverage_report(safe_path(ROOT, str(args.baseline)))[0]
        after, totals = coverage_report(safe_path(ROOT, str(args.report)))
        coverage_regressions(before, after)
        print(f"verified coverage: {totals['files']} files, {totals['bytes']} bytes")
    else:
        scan(args.languages, args.examples_only, args.binary.resolve(), args.report_dir, args.baseline_dir)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        sys.exit(f"dataset: {error}")
