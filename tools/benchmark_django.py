"""Compare warm Django parse and declaration-index operations without running Django."""

import argparse
import ast
import json
from pathlib import Path
import platform
import statistics
import subprocess
import sys
import time


def definitions(tree):
    records = []
    pending = [tree]
    while pending:
        node = pending.pop()
        if isinstance(node, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            records.append((type(node).__name__, node.name, node.lineno, node.end_lineno))
        pending.extend(ast.iter_child_nodes(node))
    return records


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", type=Path, default=Path("artifacts/django-6.1.2"))
    arguments.add_argument("--worker", default="target/release/examples/bench_python")
    arguments.add_argument("--samples", type=int, default=9)
    arguments.add_argument("--output", type=Path)
    arguments.add_argument("--fast", action="store_true",
                           help="measure structural indexing modes after exact parity verification")
    args = arguments.parse_args()
    if args.fast:
        subprocess.run([sys.executable, "tools/verify_python_index.py", "--root", str(args.root),
                        "--worker", args.worker], check=True)
    if not 3 <= args.samples <= 31:
        arguments.error("samples must be between 3 and 31")
    coverage = args.root / "asast-coverage.tsv"
    source_root = args.root / "source"
    files = []
    fingerprint = 0xCBF29CE484222325
    for row in coverage.read_text().splitlines()[1:]:
        name, status, _, _ = row.split("\t")
        path = source_root / name
        raw = path.read_bytes()
        for byte in name.encode() + b"\0" + raw + b"\0":
            fingerprint = ((fingerprint ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
        text = raw.decode("utf-8")
        files.append((path, text, status == "clean" and bool(raw)))
    shared = [file for file in files if file[2]]
    worker = subprocess.Popen([args.worker, str(source_root), str(coverage)],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    try:
        ready = worker.stdout.readline().strip().split("\t")
        expected = ["ready", str(len(files)), str(sum(len(f[1].encode()) for f in files)),
                    str(len(shared)), str(sum(len(f[1].encode()) for f in shared)), f"{fingerprint:016x}"]
        if ready != expected:
            raise RuntimeError(f"worker corpus mismatch: {ready} != {expected}")

        def assembly(mode, group, iterations):
            worker.stdin.write(f"{mode} {group} {iterations}\n")
            worker.stdin.flush()
            result = worker.stdout.readline().strip().split("\t")
            if len(result) != 6 or result[0] != "result":
                raise RuntimeError(f"invalid worker result: {result}")
            return float(result[1]), tuple(map(int, result[2:]))

        def standard(selected, mode, iterations):
            start = time.perf_counter()
            count = 0
            for _ in range(iterations):
                count = 0
                for path, source, _ in selected:
                    text = path.read_bytes().decode("utf-8") if mode == "index" else source
                    tree = ast.parse(text, filename=str(path))
                    if mode == "index":
                        records = definitions(tree)
                        count += len(records)
                        del records
                    del tree
            return (time.perf_counter() - start) / iterations, count

        report = {"machine": platform.platform(), "python": sys.version,
                  "files": len(files), "bytes": sum(len(f[1].encode()) for f in files),
                  "shared_files": len(shared), "shared_bytes": sum(len(f[1].encode()) for f in shared),
                  "corpus_fnv64": f"{fingerprint:016x}", "samples": args.samples,
                  "structural_index_not_full_ast": args.fast, "results": []}
        for group, selected in [("all", files), ("shared", shared)]:
            modes = (("outline", "parse"), ("index_fast", "index")) if args.fast else (("parse", "parse"), ("index", "index"))
            for mode, baseline_mode in modes:
                a0, expected_counts = assembly(mode, group, 1)
                p0, expected_definitions = standard(selected, baseline_mode, 1)
                _, ast_declaration_count = standard(selected, "index", 1) if args.fast else (None, expected_definitions)
                if args.fast and (expected_counts[0:3] != (len(selected), 0, 0)
                                  or expected_counts[3] != ast_declaration_count):
                    raise RuntimeError(f"unexpected structural-index worker counts: {expected_counts}")
                iterations = max(1, min(100, int(0.15 / max(a0, p0)) + 1))
                a_samples, p_samples = [], []
                for sample in range(args.samples):
                    if sample % 2 == 0:
                        av, counts = assembly(mode, group, iterations)
                        pv, definition_count = standard(selected, baseline_mode, iterations)
                    else:
                        pv, definition_count = standard(selected, baseline_mode, iterations)
                        av, counts = assembly(mode, group, iterations)
                    assert counts == expected_counts
                    assert definition_count == expected_definitions
                    a_samples.append(av)
                    p_samples.append(pv)
                am, pm = statistics.median(a_samples), statistics.median(p_samples)
                size = sum(len(f[1].encode()) for f in selected)
                result = {"group": group, "mode": mode, "baseline": baseline_mode,
                          "files": len(selected), "bytes": size,
                          "iterations": iterations, "asast_ms": am * 1000, "ast_ms": pm * 1000,
                          "ast_over_asast": pm / am, "asast_MiB_s": size / am / 1048576,
                          "ast_MiB_s": size / pm / 1048576,
                          "asast_samples_ms": [s * 1000 for s in a_samples],
                          "ast_samples_ms": [s * 1000 for s in p_samples]}
                if args.fast:
                    result.update({"index_files": expected_counts[0],
                                   "index_declarations": expected_counts[3],
                                   "ast_declarations": ast_declaration_count})
                else:
                    result.update({"asast_clean": expected_counts[0],
                                   "asast_recovered": expected_counts[1],
                                   "asast_errors": expected_counts[2],
                                   "asast_declarations": expected_counts[3],
                                   "ast_declarations": expected_definitions})
                report["results"].append(result)
                label = "structural-index" if args.fast else "asast"
                print(f'{group} {mode}: {label}={am * 1000:.3f} ms ast={pm * 1000:.3f} ms ratio={pm/am:.3f}', flush=True)
        destination = args.output or args.root / "benchmark.json"
        destination.write_text(json.dumps(report, indent=2) + "\n")
        print(f"Saved {destination}")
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
            raise RuntimeError(f"benchmark worker exited {worker.returncode}")


if __name__ == "__main__":
    main()
