#!/usr/bin/env python3
"""Fetch pinned Tree-sitter repositories and extract their test corpora."""

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[2]
HERE = ROOT / "tools" / "parity"
ARTIFACTS = ROOT / "artifacts" / "parity-corpus"
SNAPSHOTS = ROOT / "artifacts" / "parity-corpus-snapshots"
LOCK = HERE / "pins.lock.json"
LANG_EXT = {"python": "py", "go": "go", "c": "c", "html": "html",
            "javascript": "js", "bash": "sh", "rust": "rs", "php": "php",
            "typescript": "ts", "java": "java", "cpp": "cpp", "csharp": "cs"}
REPO_NAMES = {"csharp": "c-sharp"}


def safe_path(root, relative):
    if (not isinstance(relative, str) or not relative or "\\" in relative
            or PurePosixPath(relative).is_absolute()
            or any(part in ("", ".", "..") for part in relative.split("/"))):
        raise ValueError(f"unsafe relative path: {relative!r}")
    root = root.resolve()
    target = root.joinpath(*relative.split("/"))
    if not target.resolve(strict=False).is_relative_to(root):
        raise ValueError(f"path escapes root: {relative!r}")
    current = root
    for part in relative.split("/"):
        current /= part
        if current.is_symlink():
            raise ValueError(f"symlink in path: {current}")
    return target


def sha(data):
    return hashlib.sha256(data).hexdigest()


def check_unique_ids(cases):
    ids = [case["id"] for case in cases]
    if len(ids) != len(set(ids)):
        raise ValueError("duplicate case identity")


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", dir=path.parent,
                                     prefix=".corpus-", delete=False) as handle:
        staged = Path(handle.name)
        handle.write(json.dumps(value, indent=2, sort_keys=True) + "\n")
        handle.flush()
        os.fsync(handle.fileno())
    try:
        staged.replace(path)
    except OSError:
        staged.unlink(missing_ok=True)
        raise


def config():
    value = read_json(HERE / "pins.json")
    if value.get("schema_version") != 1:
        raise ValueError("unsupported pin config schema")
    seen = set()
    for grammar in value["grammars"]:
        language = grammar.get("language", "")
        if (language not in LANG_EXT or language in seen
                or not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", grammar.get("tag", ""))
                or grammar.get("repository") != f"https://github.com/tree-sitter/tree-sitter-{REPO_NAMES.get(language, language)}.git"):
            raise ValueError(f"invalid or duplicate grammar pin: {language}")
        seen.add(language)
    return value["grammars"]


def git(*args, **kwargs):
    return subprocess.run(["git", "--no-replace-objects", *map(str, args)],
                          check=True, **kwargs)


def resolve(repository, tag):
    rows = git("ls-remote", repository, f"refs/tags/{tag}", f"refs/tags/{tag}^{{}}",
               stdout=subprocess.PIPE).stdout.decode("ascii").splitlines()
    refs = {line.split()[1]: line.split()[0] for line in rows if len(line.split()) == 2}
    revision = refs.get(f"refs/tags/{tag}^{{}}", refs.get(f"refs/tags/{tag}"))
    if not revision or not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError(f"cannot resolve explicit tag {tag} at {repository}")
    return revision


def git_tree_paths(repo, revision):
    rows = git("-C", repo, "ls-tree", "-r", "-z", "--full-tree", revision,
               stdout=subprocess.PIPE).stdout.split(b"\0")
    paths = []
    for row in rows:
        if not row:
            continue
        info, raw_path = row.split(b"\t", 1)
        mode, kind, _ = info.decode("ascii").split()
        name = raw_path.decode("utf-8", "strict")
        safe_path(ROOT, "artifacts/parity-corpus-snapshots/" + name)
        if kind != "blob" or mode not in ("100644", "100755"):
            raise ValueError(f"unsupported Git tree entry {mode} {kind}: {name}")
        paths.append(name)
    return paths


def git_snapshot(repo, revision, destination):
    rows = git("-C", repo, "ls-tree", "-r", "-z", "--full-tree", revision,
               stdout=subprocess.PIPE).stdout.split(b"\0")
    for row in rows:
        if not row:
            continue
        info, raw_path = row.split(b"\t", 1)
        mode, kind, oid = info.decode("ascii").split()
        name = raw_path.decode("utf-8", "strict")
        if kind != "blob":
            continue
        if mode not in ("100644", "100755"):
            raise ValueError(f"unsupported upstream entry mode {mode}: {name}")
        target = safe_path(destination, name)
        target.parent.mkdir(parents=True, exist_ok=True)
        data = git("-C", repo, "cat-file", "blob", oid, stdout=subprocess.PIPE).stdout
        if len(data) > 256 * 1024 * 1024:
            raise ValueError(f"upstream file too large: {name}")
        with target.open("xb") as handle:
            handle.write(data)
        target.chmod(0o755 if mode == "100755" else 0o644)


def corpus_files(snapshot):
    found = []
    for path in snapshot.rglob("*"):
        if path.is_symlink():
            raise ValueError(f"symlink in snapshot: {path}")
        if not path.is_file():
            continue
        parts = path.relative_to(snapshot).parts
        if any(part == "test" and any(name == "corpus" or name.startswith("corpus_")
                                       for name in parts[index + 1:])
               for index, part in enumerate(parts[:-1])):
            found.append(path)
    return sorted(found)


def _lines(data):
    return data.splitlines(keepends=True)


def _strip_eol(line):
    return line.rstrip(b"\r\n")


def parse_corpus(data, source_path):
    """Return complete cases; all offsets and source bytes refer to original file."""
    lines = _lines(data)
    cases = []
    i = 0
    while i < len(lines):
        if not re.fullmatch(rb"={3,}", _strip_eol(lines[i])):
            if _strip_eol(lines[i]) == b"" or lines[i].lstrip().startswith(b"#"):
                i += 1
                continue
            raise ValueError(f"expected case header at {source_path}:{i + 1}")
        header_line = i + 1
        i += 1
        if i >= len(lines):
            raise ValueError(f"truncated case name at {source_path}:{header_line}")
        name = _strip_eol(lines[i]).decode("utf-8", "strict").strip()
        if not name:
            raise ValueError(f"empty case name at {source_path}:{i + 1}")
        i += 1
        flags = sorted(set(re.findall(r"\[([^\]]+)\]", name)))
        while i < len(lines) and _strip_eol(lines[i]).startswith(b":"):
            flags.append(_strip_eol(lines[i]).decode("utf-8", "strict")[1:].strip())
            i += 1
        if i >= len(lines) or not re.fullmatch(rb"={3,}", _strip_eol(lines[i])):
            raise ValueError(f"missing case header close at {source_path}:{i + 1}")
        i += 1
        source_start = i
        while i < len(lines) and not re.fullmatch(rb"-{3,}", _strip_eol(lines[i])):
            if re.fullmatch(rb"={3,}", _strip_eol(lines[i])):
                raise ValueError(f"missing source separator at {source_path}:{i + 1}")
            i += 1
        if i >= len(lines):
            raise ValueError(f"truncated source at {source_path}:{header_line}")
        source = b"".join(lines[source_start:i])
        i += 1
        tree_start = i
        while i < len(lines) and not re.fullmatch(rb"={3,}", _strip_eol(lines[i])):
            i += 1
        tree = b"".join(lines[tree_start:i])
        if not tree.strip():
            raise ValueError(f"missing expected tree at {source_path}:{header_line}")
        case_id = f"{source_path}:{header_line}:{name}"
        if any(case["id"] == case_id for case in cases):
            raise ValueError(f"duplicate case identity: {case_id}")
        if not tree.rstrip().endswith(b")"):
            raise ValueError(f"truncated expected tree at {source_path}:{header_line}")
        flags = sorted(set(flags))
        cases.append({"id": case_id, "name": name, "original_path": source_path,
                      "line": header_line, "source": source, "expected_tree": tree,
                      "flags": flags, "source_sha256": sha(source), "result": "not-run"})
    if not cases:
        raise ValueError(f"no cases in corpus file: {source_path}")
    return cases


def manifest_entry(language, input_path):
    prefix = f"artifacts/parity-corpus-inputs/{language}/"
    if not input_path.startswith(prefix):
        raise ValueError(f"input path is outside its language root: {input_path}")
    relative = input_path[len(prefix):]
    safe_path(Path("/"), relative)
    return relative


def route(language, flags):
    flag_variants = {
        "php": {"language(php_only)": "php_only"},
        "typescript": {"language(typescript)": "typescript", "language(tsx)": "tsx"},
    }
    known_flags = flag_variants.get(language, {})
    language_flags = {flag for flag in flags if flag.startswith("language(")}
    unknown_flags = language_flags - known_flags.keys()
    if unknown_flags:
        raise ValueError(f"unsupported language variants for {language}: {sorted(unknown_flags)}")
    variants = {variant for flag, variant in known_flags.items() if flag in flags}
    if len(variants) > 1:
        raise ValueError(f"conflicting language variants for {language}: {sorted(variants)}")
    variant = next(iter(variants), "default")
    extension = LANG_EXT[language]
    return variant, extension if variant == "default" else f"{extension}.{variant}"


def input_path(language, case):
    variant, extension = route(language, case["flags"])
    return (f"artifacts/parity-corpus-inputs/{language}/"
            f"{sha(case['id'].encode())}.{extension}")


def fetch():
    pins = config()
    previous = read_json(LOCK) if LOCK.exists() else {"schema_version": 1, "grammars": []}
    old = {item["language"]: item for item in previous["grammars"]}
    entries = []
    for pin in pins:
        language = pin["language"]
        cached = safe_path(ROOT, f"artifacts/parity-corpus-cache/{language}")
        if not cached.exists():
            cached.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run(
                ["git", "clone", "--bare", "--depth", "1", "--branch", pin["tag"], pin["repository"], str(cached)],
                check=True,
            )
        origin = git("-C", cached, "remote", "get-url", "origin", stdout=subprocess.PIPE).stdout.decode().strip()
        if origin != pin["repository"]:
            raise ValueError(f"cache origin mismatch: {language}")
        locked = old.get(language)
        if locked:
            if (locked["repository"], locked["tag"]) != (pin["repository"], pin["tag"]):
                raise ValueError(f"pin changed; explicit lock update required: {language}")
            revision = locked["revision"]
            if subprocess.run(["git", "--no-replace-objects", "-C", str(cached), "cat-file", "-e", revision + "^{commit}"],
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode != 0:
                git("-C", cached, "fetch", "--depth", "1", "origin", revision)
            git("-C", cached, "cat-file", "-e", revision + "^{commit}")
        else:
            revision = resolve(pin["repository"], pin["tag"])
        snapshot = safe_path(SNAPSHOTS, language)
        if locked:
            entry = locked
            if not snapshot.exists():
                snapshot.parent.mkdir(parents=True, exist_ok=True)
                with tempfile.TemporaryDirectory(prefix=f".{language}-", dir=snapshot.parent) as temporary:
                    staged = Path(temporary) / "tree"
                    staged.mkdir()
                    git_snapshot(cached, revision, staged)
                    inventory = inventory_tree(staged)
                    tree_paths = git_tree_paths(cached, revision)
                    if (sorted(item["path"] for item in inventory) != sorted(tree_paths)
                            or len(inventory) != entry["files"]
                            or sum(item["bytes"] for item in inventory) != entry["bytes"]
                            or sha(json.dumps(inventory, sort_keys=True).encode()) != entry["tree_sha256"]):
                        raise ValueError(f"locked snapshot changed: {language}")
                    staged.rename(snapshot)
            elif not snapshot.is_dir():
                raise ValueError(f"locked snapshot is missing: {language}")
            else:
                inventory = inventory_tree(snapshot)
                if (len(inventory) != entry["files"] or sum(item["bytes"] for item in inventory) != entry["bytes"]
                        or sha(json.dumps(inventory, sort_keys=True).encode()) != entry["tree_sha256"]):
                    raise ValueError(f"locked snapshot changed: {language}")
        else:
            if snapshot.exists():
                raise ValueError(f"unlocked snapshot exists; review it explicitly: {language}")
            snapshot.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.TemporaryDirectory(prefix=f".{language}-", dir=snapshot.parent) as temporary:
                staged = Path(temporary) / "tree"
                staged.mkdir()
                git_snapshot(cached, revision, staged)
                licenses = sorted(p.relative_to(staged).as_posix() for p in staged.rglob("*")
                                  if p.is_file() and p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING")))
                if not licenses:
                    raise ValueError(f"missing upstream license: {language}")
                inventory = inventory_tree(staged)
                tree_paths = git_tree_paths(cached, revision)
                if sorted(item["path"] for item in inventory) != sorted(tree_paths):
                    raise ValueError(f"snapshot does not match complete Git file inventory: {language}")
                entry = {**pin, "revision": revision, "snapshot": snapshot.relative_to(ROOT).as_posix(),
                         "files": len(inventory), "bytes": sum(item["bytes"] for item in inventory),
                         "tree_sha256": sha(json.dumps(inventory, sort_keys=True).encode()), "licenses": licenses}
                staged.rename(snapshot)
        entries.append(entry)
        write_json(LOCK, {"schema_version": 1, "grammars": entries + [
            item for item in previous["grammars"] if item["language"] not in {e["language"] for e in entries}]})
        print(f"fetched {language}: {entry['files']} files, {entry['bytes']} bytes, {revision}", flush=True)


def inventory_tree(root):
    values = []
    for path in root.rglob("*"):
        if path.is_symlink():
            raise ValueError(f"symlink in snapshot: {path}")
        if path.is_file():
            data = path.read_bytes()
            values.append({"path": path.relative_to(root).as_posix(), "bytes": len(data),
                           "sha256": sha(data)})
    return sorted(values, key=lambda item: item["path"])


def extract():
    lock = read_json(LOCK)
    all_cases, manifests = [], {}
    source_inventories = []
    seen = set()
    for grammar in lock["grammars"]:
        language = grammar["language"]
        snapshot = safe_path(ROOT, grammar["snapshot"])
        inventory = inventory_tree(snapshot)
        if (len(inventory) != grammar["files"] or sum(x["bytes"] for x in inventory) != grammar["bytes"]
                or sha(json.dumps(inventory, sort_keys=True).encode()) != grammar["tree_sha256"]):
            raise ValueError(f"pinned snapshot changed: {language}")
        cache = safe_path(ROOT, f"artifacts/parity-corpus-cache/{language}")
        tree_paths = git_tree_paths(cache, grammar["revision"])
        snapshot_paths = [item["path"] for item in inventory]
        if sorted(tree_paths) != sorted(snapshot_paths):
            raise ValueError(f"Git tree and snapshot file inventories differ: {language}")
        corpus_paths = corpus_files(snapshot)
        corpus_names = {path.relative_to(snapshot).as_posix() for path in corpus_paths}
        if not corpus_paths:
            raise ValueError(f"no upstream corpus files found: {language}")
        per_source = []
        for corpus_file in corpus_paths:
            original = corpus_file.relative_to(snapshot).as_posix()
            cases = parse_corpus(corpus_file.read_bytes(), original)
            per_source.append({"path": original, "cases": len(cases), "bytes": corpus_file.stat().st_size})
            for case in cases:
                case["id"] = f"{language}:{case['id']}"
                if case["id"] in seen:
                    raise ValueError(f"duplicate case identity: {case['id']}")
                seen.add(case["id"])
                case["language"] = language
                case["variant"] = route(language, case["flags"])[0]
                case["repository"] = grammar["repository"]
                case["revision"] = grammar["revision"]
                case["license_paths"] = grammar["licenses"]
                case["input_path"] = input_path(language, case)
                all_cases.append(case)
                manifests.setdefault(language, []).append(case["input_path"])
        source_inventories.append({
            "language": language,
            "repository": grammar["repository"],
            "revision": grammar["revision"],
            "git_tree_files": len(tree_paths),
            "snapshot_files": len(snapshot_paths),
            "parsed_corpus_files": len(corpus_names),
            "parsed_corpus_cases": sum(item["cases"] for item in per_source),
            "corpus_files": per_source,
            "excluded_files": [
                {"path": name, "reason": "outside_test_corpus_directory"}
                for name in snapshot_paths if name not in corpus_names
            ],
        })
    if not all_cases:
        raise ValueError("no upstream corpus cases found")
    out = safe_path(ROOT, "artifacts/parity-corpus-inputs")
    out.mkdir(parents=True, exist_ok=True)
    cases_path = ARTIFACTS / "cases.json"
    previous = read_json(cases_path)["cases"] if cases_path.exists() else []
    for language in sorted(manifests):
        language_dir = safe_path(out, language)
        selected = [case for case in all_cases if case["language"] == language]
        if language_dir.exists():
            expected_paths = {safe_path(ROOT, case["input_path"]) for case in selected}
            previous_paths = {
                safe_path(ROOT, case["input_path"]): bytes.fromhex(case["source"])
                for case in previous if case["language"] == language
            }
            for stale_path, old_source in previous_paths.items():
                if stale_path not in expected_paths and stale_path.is_file():
                    if stale_path.read_bytes() != old_source:
                        raise ValueError(f"existing generated input differs: {stale_path}")
                    stale_path.unlink()
            actual_paths = {path for path in language_dir.iterdir() if path.is_file()}
            if actual_paths - expected_paths:
                raise ValueError(f"generated input inventory differs: {language}")
            for case in selected:
                path = safe_path(ROOT, case["input_path"])
                if not path.exists():
                    path.write_bytes(case["source"])
                elif not path.is_file() or path.read_bytes() != case["source"]:
                    raise ValueError(f"existing generated input differs: {case['input_path']}")
            actual_paths = {path for path in language_dir.iterdir() if path.is_file()}
            if actual_paths != expected_paths:
                raise ValueError(f"generated input inventory differs: {language}")
            continue
        with tempfile.TemporaryDirectory(prefix=f".{language}-", dir=out) as temporary:
            staged = Path(temporary) / language
            staged.mkdir()
            for case in selected:
                target = safe_path(staged, PurePosixPath(case["input_path"]).name)
                target.write_bytes(case["source"])
            staged.rename(language_dir)
    index_cases = [{key: (value.hex() if key in ("source", "expected_tree") else value)
                    for key, value in case.items()} for case in all_cases]
    if cases_path.exists():
        prior = {case["id"]: case for case in previous}
        current = {case["id"]: case for case in index_cases}
        for case_id, old in prior.items():
            if case_id not in current:
                raise ValueError(f"previously extracted case disappeared: {case_id}")
            if any(old[key] != current[case_id][key] for key in (
                    "source", "expected_tree", "source_sha256", "original_path", "line", "name")):
                raise ValueError(f"previously extracted case changed: {case_id}")
            current[case_id]["result"] = old["result"]
        index_cases = list(current.values())
    write_json(cases_path, {"schema_version": 1, "cases": index_cases})
    write_json(ARTIFACTS / "inventory.json", {"schema_version": 1, "grammars": source_inventories})
    manifest_dir = safe_path(ROOT, "artifacts/parity-corpus-manifests")
    manifest_dir.mkdir(parents=True, exist_ok=True)
    for language, paths in sorted(manifests.items()):
        target = safe_path(manifest_dir, f"{language}.inputs.txt")
        text = "\n".join(sorted(manifest_entry(language, path) for path in paths)) + "\n"
        with tempfile.NamedTemporaryFile("w", encoding="utf-8", dir=manifest_dir,
                                         prefix=f".{language}-", delete=False) as handle:
            staged_manifest = Path(handle.name)
            handle.write(text)
        staged_manifest.replace(target)
        records = [case for case in all_cases if case["language"] == language]
        print(f"{language}: {len(records)} cases, {len({x['original_path'] for x in records})} files, "
              f"{sum(len(x['source']) for x in records)} bytes", flush=True)


def verify():
    lock = read_json(LOCK)
    pins = config()
    if [x["language"] for x in lock["grammars"]] != [x["language"] for x in pins]:
        raise ValueError("lock inventory differs from pins.json")
    for pin, entry in zip(pins, lock["grammars"], strict=True):
        if any(entry.get(key) != pin.get(key) for key in ("language", "repository", "tag")):
            raise ValueError(f"lock config mismatch: {pin['language']}")
        snapshot = safe_path(ROOT, entry["snapshot"])
        contents = inventory_tree(snapshot)
        if len(contents) != entry["files"] or sum(x["bytes"] for x in contents) != entry["bytes"] or sha(
                json.dumps(contents, sort_keys=True).encode()) != entry["tree_sha256"]:
            raise ValueError(f"pinned content changed: {pin['language']}")
    cases_path = ARTIFACTS / "cases.json"
    cases = read_json(cases_path)["cases"]
    check_unique_ids(cases)
    totals = {}
    for case in cases:
        if case["result"] not in ("not-run", "clean", "syntax-error", "runtime-error", "invalid-utf8"):
            raise ValueError(f"unknown case result: {case['id']}")
        source = bytes.fromhex(case["source"])
        tree = bytes.fromhex(case["expected_tree"])
        if not tree.rstrip().endswith(b")"):
            raise ValueError(f"truncated expected tree: {case['id']}")
        if sha(source) != case["source_sha256"]:
            raise ValueError(f"source hash mismatch: {case['id']}")
        path = safe_path(ROOT, case["input_path"])
        if path.read_bytes() != source:
            raise ValueError(f"generated input differs from source: {case['id']}")
        row = totals.setdefault(case["language"], {"cases": 0, "files": set(), "bytes": 0})
        row["cases"] += 1
        row["files"].add(case["original_path"])
        row["bytes"] += len(source)
    for language, row in sorted(totals.items()):
        manifest = safe_path(ROOT, f"artifacts/parity-corpus-manifests/{language}.inputs.txt").read_text(encoding="utf-8").splitlines()
        expected = sorted(manifest_entry(language, case["input_path"]) for case in cases
                          if case["language"] == language)
        if manifest != expected or len(manifest) != len(set(manifest)):
            raise ValueError(f"input manifest inventory mismatch: {language}")
        print(f"{language}: {row['cases']} cases, {len(row['files'])} files, {row['bytes']} bytes", flush=True)


def main():
    if len(sys.argv) != 2 or sys.argv[1] not in ("fetch", "extract", "verify"):
        raise SystemExit("usage: corpus.py fetch|extract|verify")
    {"fetch": fetch, "extract": extract, "verify": verify}[sys.argv[1]]()


if __name__ == "__main__":
    main()
