# Django Source Tree

The index uses the official Django 6.1.2 source release from PyPI.
The builder checks the archive SHA-256 before reading source members.
It indexes all `.py` files under the released `django/` package.
It excludes the separate test suite, documentation, templates, and other assets.
The package's `django/test` support code remains included.
No Django source is imported or executed.

## Build

Use Python 3.14 for the reference AST. The engine runs natively on AArch64.

```sh
curl --fail --location https://files.pythonhosted.org/packages/89/24/20d187a22ac821288b53c53b8f696019dcb0c7b4f973f052ade19392c74d/django-6.1.2.tar.gz --output target/django-6.1.2.tar.gz
python3.14 tools/django_tree.py test
python3.14 tools/django_tree.py build
cargo run -p asast --release --example index_python -- artifacts/django-6.1.2/source artifacts/django-6.1.2
python3.14 tools/django_tree.py summarize
python3.14 tools/django_tree.py verify
```

## Artifacts

Generated artifacts remain outside version control under `artifacts/django-6.1.2/`.

| Path | Contents |
| --- | --- |
| `source/` | Extracted Python source files |
| `index.json` | Module metrics and nested class/function declarations with line spans |
| `reference-ast/` | Complete per-module Python ASTs, flattened and gzip-compressed |
| `asast-trees/` | Assembly-generated node arenas, including recovery nodes |
| `asast-symbols.tsv` | Symbol ID to grammar name mapping |
| `asast-coverage.tsv` | Per-module assembly diagnostics and node counts |
| `summary.json` | Aggregate measured totals and largest modules |
| `drilldown.json` | Package-level counts for the largest subtrees |
| `source-tree.html` | Expandable folder, module, class, and function hierarchy |

Reference ASTs use Python's `ast.parse`, not the assembly engine.
The assembly grammar is a Python subset. Most Django modules require recovery.
The hierarchy uses reference AST declarations so it does not present partial
assembly parses as a complete view. Coverage is shown separately per module.
No-diagnostic assembly parsing is not proof of full Python syntax validation.
See `tools/BENCHMARK_DJANGO.md` for measured indexing and parsing timings.

Assembly nodes contain eight integers in ABI order: symbol, flags, start byte,
end byte, first child, last child, next sibling, and parent.
The sentinel `4294967295` means no node. Reference AST edges identify the Python
field name and child index. Reference AST columns are UTF-8 byte offsets.
