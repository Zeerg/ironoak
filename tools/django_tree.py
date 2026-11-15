"""Build a pinned Django source hierarchy without importing Django."""

import argparse
import ast
from collections import Counter
import gzip
import hashlib
import html
import json
from pathlib import Path
import sys
import tarfile
import tokenize
import unittest

VERSION = "6.1.2"
SHA256 = "a1e92451ccb8b514e91bbb3b6d186d20b4030558f116b5d9de6535455ff210b7"
URL = (
    "https://files.pythonhosted.org/packages/89/24/"
    "20d187a22ac821288b53c53b8f696019dcb0c7b4f973f052ade19392c74d/django-6.1.2.tar.gz"
)


def declarations(body):
    """Retain declaration nesting and original line spans."""
    result = []
    for node in body:
        if isinstance(node, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            result.append({
                "name": node.name,
                "kind": type(node).__name__,
                "line": node.lineno,
                "end_line": node.end_lineno,
                "children": declarations(node.body),
            })
        else:
            for _, value in ast.iter_fields(node):
                if isinstance(value, list):
                    result.extend(declarations([child for child in value if isinstance(child, ast.AST)]))
                elif isinstance(value, ast.AST):
                    result.extend(declarations([value]))
    return result


def flat_ast(root):
    """Store every AST node and its field-labeled edges without recursive encoding."""
    nodes = []
    pending = [(root, None, None)]
    while pending:
        node, parent, edge = pending.pop()
        index = len(nodes)
        record = {"kind": type(node).__name__, "children": []}
        for key in ("lineno", "col_offset", "end_lineno", "end_col_offset"):
            if hasattr(node, key):
                record[key] = getattr(node, key)
        fields = {}
        children = []
        for key, value in ast.iter_fields(node):
            if isinstance(value, ast.AST):
                children.append((value, index, key))
            elif isinstance(value, list):
                for child_index, child in enumerate(value):
                    if isinstance(child, ast.AST):
                        children.append((child, index, f"{key}[{child_index}]"))
                if value and not any(isinstance(child, ast.AST) for child in value):
                    fields[key] = value
            else:
                fields[key] = value
        if fields:
            record["fields"] = fields
        nodes.append(record)
        if parent is not None:
            nodes[parent]["children"].append({"field": edge, "node": index})
        pending.extend(reversed(children))
    return nodes


def json_default(value):
    # AST constants can contain bytes, complex numbers, or Ellipsis.
    return {"python_type": type(value).__name__, "repr": repr(value)}


def store(path, value):
    payload = json.dumps(value, ensure_ascii=True, separators=(",", ":"), default=json_default).encode()
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.suffix == ".gz":
        path.write_bytes(gzip.compress(payload, mtime=0))
    else:
        path.write_bytes(payload + b"\n")


def build(archive, output):
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    if digest != SHA256:
        raise ValueError(f"archive SHA-256 mismatch: {digest}")
    source_root = output / "source"
    prefix = f"django-{VERSION}/"
    with tarfile.open(archive) as package:
        for member in package:
            if not member.isfile() or not member.name.startswith(prefix + "django/"):
                continue
            relative = Path(member.name[len(prefix):])
            if relative.is_absolute() or ".." in relative.parts:
                raise ValueError("unsafe archive member")
            if relative.suffix != ".py":
                continue
            destination = source_root / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(package.extractfile(member).read())

    files = []
    total_kinds = Counter()
    for path in sorted((source_root / "django").rglob("*.py")):
        relative = path.relative_to(source_root).as_posix()
        with tokenize.open(path) as stream:
            source = stream.read()
        tree = ast.parse(source, filename=relative)
        nodes = flat_ast(tree)
        kinds = Counter(node["kind"] for node in nodes)
        total_kinds.update(kinds)
        record = {
            "path": relative,
            "bytes": path.stat().st_size,
            "lines": len(source.splitlines()),
            "ast_nodes": len(nodes),
            "classes": kinds["ClassDef"],
            "functions": kinds["FunctionDef"],
            "async_functions": kinds["AsyncFunctionDef"],
            "declarations": declarations(tree.body),
        }
        files.append(record)
        store(output / "reference-ast" / (relative + ".json.gz"), {"path": relative, "nodes": nodes})
    index = {
        "source": {"project": "Django", "version": VERSION, "url": URL, "sha256": digest},
        "scope": "All .py files under the released django/ package; tests and documentation excluded.",
        "reference_parser": sys.version,
        "totals": {
            "files": len(files),
            **{key: sum(file[key] for file in files) for key in (
                "bytes", "lines", "ast_nodes", "classes", "functions", "async_functions"
            )},
        },
        "ast_kinds": dict(total_kinds.most_common()),
        "files": files,
    }
    store(output / "index.json", index)
    print(json.dumps(index["totals"], indent=2))


def summarize(output):
    index = json.loads((output / "index.json").read_text())
    coverage = {}
    for row in (output / "asast-coverage.tsv").read_text().splitlines()[1:]:
        path, status, errors, nodes = row.split("\t")
        coverage[path] = {"status": status, "errors": int(errors), "nodes": int(nodes)}
    assert set(coverage) == {file["path"] for file in index["files"]}
    groups = {}
    for file in index["files"]:
        file["asast"] = coverage[file["path"]]
        parts = file["path"].split("/")
        group = parts[1] if len(parts) > 2 else "(root)"
        stats = groups.setdefault(group, Counter())
        stats.update({key: file[key] for key in index["totals"] if key != "files"})
        stats["files"] += 1
        stats[file["asast"]["status"]] += 1
    clean = sum(item["status"] == "clean" for item in coverage.values())
    index["asast"] = {
        "clean": clean,
        "recovered": sum(item["status"] == "recovered" for item in coverage.values()),
        "failed": sum(item["status"] == "failed" for item in coverage.values()),
        "clean_empty_files": sum(file["asast"]["status"] == "clean" and file["lines"] == 0 for file in index["files"]),
        "note": "Clean means no reported diagnostics, not complete Python grammar validation.",
    }
    store(output / "index.json", index)
    summary = {
        "version": VERSION, "totals": index["totals"], "asast": index["asast"],
        "packages": sorted([{"name": name, **stats} for name, stats in groups.items()], key=lambda row: -row["lines"]),
        "largest_files": sorted([{key: file[key] for key in ("path", "lines", "classes", "functions", "async_functions", "asast")} for file in index["files"]], key=lambda row: -row["lines"])[:12],
        "ast_kinds": dict(list(index["ast_kinds"].items())[:15]),
    }
    store(output / "summary.json", summary)
    drilldown = {}
    for parent in ("django/db", "django/contrib", "django/core"):
        children = {}
        for file in index["files"]:
            if not file["path"].startswith(parent + "/"):
                continue
            suffix = file["path"][len(parent) + 1:]
            name = suffix.split("/")[0] if "/" in suffix else "(modules)"
            stats = children.setdefault(name, Counter())
            stats["files"] += 1
            stats["lines"] += file["lines"]
            stats["classes"] += file["classes"]
            stats["functions"] += file["functions"] + file["async_functions"]
        drilldown[parent] = sorted([{"name": name, **stats} for name, stats in children.items()], key=lambda row: -row["lines"])
    store(output / "drilldown.json", drilldown)
    selected = {
        "django/core/handlers/base.py": ("BaseHandler", ["load_middleware", "get_response", "get_response_async", "_get_response", "_get_response_async"]),
        "django/http/request.py": ("HttpRequest", ["__init__", "get_host", "get_full_path", "get_signed_cookie", "is_secure"]),
        "django/urls/resolvers.py": ("URLResolver", ["__init__", "resolve", "reverse", "_reverse_with_prefix"]),
        "django/db/models/query.py": ("QuerySet", ["__init__", "aggregate", "get", "create", "filter", "exclude", "annotate"]),
    }
    focus = []
    for file in index["files"]:
        if file["path"] not in selected:
            continue
        class_name, methods = selected[file["path"]]
        node = next(item for item in file["declarations"] if item["name"] == class_name)
        focus.append({
            "path": file["path"], "lines": file["lines"], "class": class_name,
            "line": node["line"], "end_line": node["end_line"],
            "methods": [item for item in node["children"] if item["name"] in methods],
        })
    store(output / "focus.json", focus)
    render(index, output)
    print(json.dumps(summary, indent=2))


def verify(output):
    index = json.loads((output / "index.json").read_text())
    for file in index["files"]:
        source = output / "source" / file["path"]
        assert source.stat().st_size == file["bytes"]
        reference_path = output / "reference-ast" / (file["path"] + ".json.gz")
        reference = json.loads(gzip.decompress(reference_path.read_bytes()))["nodes"]
        assert len(reference) == file["ast_nodes"]
        assert reference[0]["kind"] == "Module"
        edges = [child["node"] for node in reference for child in node["children"]]
        assert sorted(edges) == list(range(1, len(reference)))
        if file["asast"]["status"] != "failed":
            assembly_path = (output / "asast-trees" / file["path"]).with_suffix(".py.json")
            assembly = json.loads(assembly_path.read_text())
            assert len(assembly["nodes"]) == file["asast"]["nodes"]
            assert assembly["errors"] == file["asast"]["errors"]
            assert 0 <= assembly["root"] < len(assembly["nodes"])
            for node in assembly["nodes"]:
                assert 0 <= node[2] <= node[3] <= file["bytes"]
                assert all(link == 0xFFFFFFFF or 0 <= link < len(assembly["nodes"]) for link in node[4:])
    print(f'Verified {len(index["files"])} source files, reference ASTs, and assembly-tree bounds.')


def render(index, output):
    def declaration(node):
        name = html.escape(node["name"])
        label = f'{node["kind"]} {name} <small>L{node["line"]}–{node["end_line"]}</small>'
        children = "".join(declaration(child) for child in node["children"])
        return f"<details><summary>{label}</summary>{children}</details>" if children else f"<div class=leaf>{label}</div>"

    root = {}
    for file in index["files"]:
        current = root
        for part in file["path"].split("/")[:-1]:
            current = current.setdefault(part, {})
        current[file["path"].split("/")[-1]] = file

    def directory(tree):
        parts = []
        for name, value in sorted(tree.items()):
            if "path" in value:
                label = f'{html.escape(name)} <small>{value["lines"]:,} lines · {value["ast_nodes"]:,} AST nodes · asast {value["asast"]["status"]}</small>'
                content = "".join(declaration(node) for node in value["declarations"])
                parts.append(f"<details><summary>{label}</summary>{content or '<small>No class or function declarations.</small>'}</details>")
            else:
                parts.append(f"<details><summary>{html.escape(name)}/</summary>{directory(value)}</details>")
        return "".join(parts)

    totals = index["totals"]
    document = f'''<!doctype html><html lang="en"><meta charset="utf-8"><title>Django {VERSION} source tree</title>
<style>body{{font:14px system-ui;max-width:1150px;margin:24px auto;color:#20252b;background:#fafafa}}h1{{font-size:21px}}details{{margin:4px 0 4px 18px}}summary{{cursor:pointer;padding:3px 0}}small{{color:#66717c;margin-left:10px}}.leaf{{margin:4px 0 4px 18px}}header{{border-bottom:1px solid #ccd2d8;padding-bottom:14px;margin-bottom:16px}}</style>
<header><h1>Django {VERSION}: source and declaration tree</h1><p>{totals['files']:,} Python files · {totals['lines']:,} physical lines · {totals['ast_nodes']:,} reference AST nodes</p>
<p>Reference: Python {sys.version.split()[0]} ast.parse. Assembly results are labeled separately. No Django code was executed.</p>
<p>Scope: released django/ package only. Expand folders, modules, classes, and functions.</p></header>{directory(root)}</html>'''
    (output / "source-tree.html").write_text(document)


class Tests(unittest.TestCase):
    def test_flat_tree_preserves_all_nodes(self):
        tree = ast.parse("class A:\n    def f(self):\n        return 1 + 2\n")
        nodes = flat_ast(tree)
        self.assertEqual(len(nodes), sum(1 for _ in ast.walk(tree)))
        children = [edge["node"] for node in nodes for edge in node["children"]]
        self.assertEqual(sorted(children), list(range(1, len(nodes))))
        self.assertEqual(nodes[0]["kind"], "Module")

    def test_declaration_nesting_and_lines(self):
        tree = ast.parse("class A:\n    def f(self):\n        def inner():\n            pass\n")
        item = declarations(tree.body)[0]
        self.assertEqual(item["name"], "A")
        self.assertEqual(item["children"][0]["children"][0]["name"], "inner")
        self.assertEqual(item["end_line"], 4)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["build", "summarize", "verify", "test"])
    parser.add_argument("--archive", type=Path, default=Path(f"target/django-{VERSION}.tar.gz"))
    parser.add_argument("--output", type=Path, default=Path(f"artifacts/django-{VERSION}"))
    args = parser.parse_args()
    if args.mode == "test":
        result = unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(Tests))
        raise SystemExit(not result.wasSuccessful())
    if args.mode == "build":
        build(args.archive, args.output)
    elif args.mode == "summarize":
        summarize(args.output)
    else:
        verify(args.output)


if __name__ == "__main__":
    main()
