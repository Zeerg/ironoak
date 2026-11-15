# TOML Examples

These 14 valid TOML documents form a configuration set for the Harbor release taskboard.
They also include a bookstore import profile and a release calendar.
Comments explain values that an operator must understand.

| Directory | Documents |
| --- | --- |
| `python/` | Python project metadata and test-tool settings |
| `rust/` | A Cargo workspace, a taskboard application manifest, and a domain library manifest |
| `tools/` | Ruff and coverage settings |
| `service/` | Service limits, ordered routes, and logging sinks |
| `deploy/` | Local development and production planning settings |
| `data/` | A bookstore catalog, typed calendar values, and a CSV import profile |

The Cargo manifests show package relationships. They do not include Rust source targets.
The Python manifest describes package metadata. It does not include a package build backend.
These files are configuration examples, not deployable applications.
The production domain uses `.example`. No document contains credentials.
No tool, package, or service must be installed to parse the files.

Run these commands from the repository root with Python 3.12:

```sh
python3.12 -m unittest discover -s dataset/toml/examples -p 'test_*.py' -v
python3.12 -c 'from pathlib import Path; import tomllib; paths = sorted(Path("dataset/toml/examples").rglob("*.toml")); [tomllib.loads(p.read_text(encoding="utf-8")) for p in paths]; print(f"Parsed {len(paths)} TOML documents")'
```

The tests use only `tomllib`, `datetime`, `pathlib`, and `unittest` from the standard library.
They check typed dates, workspace links, routing targets, deployment ports, and catalog totals.
They do not run Cargo, Ruff, coverage, or a deployment tool.
No command was run when these examples were authored.
