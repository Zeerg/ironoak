use ironoak::{Edit, Language, Parser, PrecompiledGrammar};
use std::io::Write;
use std::process::{Command, Stdio};

#[path = "../common/mod.rs"]
mod common;

fn native_accepts(source: &str, expected: bool) {
    let mut child = Command::new("python3")
        .args([
            "-c",
            "import ast,sys; compile(sys.stdin.read(), '<fixture>', 'exec', ast.PyCF_ONLY_AST)",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("python3 is required for syntax-only validation");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    assert_eq!(child.wait().unwrap().success(), expected, "{source}");
}

#[test]
fn parenthesized_imports_and_annotation_only_fields_keep_exact_trees() {
    let language = Language::python();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for source in [
        "from typing import (List, Optional as Maybe,)\n",
        "from typing import (\n    List,\n    Optional,\n)\n",
        "from .types import (Name, Other,)\n",
        "from .types import (Name, Other)\n",
        "from . import (name,)\n",
        "class Item:\n    name: str\n    price: float\n",
        "name: str\nname: str = 'first'\n",
        "obj.value: int\nitems[0]: int\n",
    ] {
        native_accepts(source, true);
        let mut parser = Parser::new(image.language());
        let tree = parser.parse(source).unwrap();
        assert!(!tree.root().has_error(), "{source}: {}", tree.sexp());
        common::assert_tree(&tree);
        assert_eq!(tree.source(), source);
        let builtin = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.nodes(), builtin.nodes());

        let changed = format!("{source}\n");
        let incremental = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: source.len() as u32,
                    old_end_byte: source.len() as u32,
                    new_end_byte: changed.len() as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(image.language()).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes());
        common::assert_tree(&incremental);
    }

    let source = "class Item:\n    name: str\n    price: float\n";
    let tree = Parser::new(language).parse(source).unwrap();
    for text in ["name: str", "price: float"] {
        let start = source.find(text).unwrap() as u32;
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some("assignment")
                    && node.start_byte == start
                    && node.end_byte == start + text.len() as u32
            }),
            "missing annotation node for {text}"
        );
    }
}

#[test]
fn import_commas_and_annotations_reject_invalid_forms() {
    let language = Language::python();
    for source in [
        "import a,\n",
        "from typing import a,\n",
        "from typing import (,a)\n",
        "from typing import (a,,)\n",
        "from . import (a,,b)\n",
        "x:\n",
        "x: = 1\n",
        "x: int =\n",
        "a,b: int\n",
    ] {
        native_accepts(source, false);
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        common::assert_tree(&tree);
    }
}

#[test]
fn framework_generators_targets_and_subscripts_preserve_expression_nodes() {
    let language = Language::python();
    for source in [
        "from .. import typing as ft\nfrom ...utils import needs_py39\n",
        "value: Annotated[bool, Doc('flag'), deprecated('old'),]\n",
        "callback = lambda: fixed\n",
        "first, second = create(), create()\n",
        "for name, description in entries:\n    use(name, description)\n",
        "mapping = {k: value for k, value in entries if value}\n",
        "values = [value for group in groups for value in group if value]\n",
        "found = any(test(tag) for tag in tags)\n",
        "counts = Counter(tag for note in notes for tag in note.tags)\n",
        "items = (item for item in values if item > 0)\n",
        "result = call((item for item in values), other)\n",
        "del self._notes[note_id]\n",
        "limit = 500_000\nmask = 0x_FF_FF\nbits = 0b_1010_0101\noctal = 0o_7_5_5\n",
        "small = .5\nlarge = 1.\nscientific = 1_0.5_0e+1_0\nzeros = 0_0\n",
        "pattern = r'(?i)\\bexpires=([^;]+)\\w+\\s*\\d'\n",
        "first = rb'\\xg\\w'\nsecond = Br'\\w\\s'\n",
        "message = 'first ' f'{value}' ' last'\njoined = f'{first}' f'{second}'\n",
        "updated = model_copy(update={**changes, 'updated_at': clock()})\n",
        "def values(source):\n    yield from source\nvalue = ~left & right ^ other | mask << shift\nproduct = left @ right\n",
    ] {
        native_accepts(source, true);
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{source}: {}", tree.sexp());
        common::assert_tree(&tree);
        assert_eq!(tree.source(), source);
    }
    let source = "found = any(test(tag) for tag in tags if tag)\n";
    let tree = Parser::new(language).parse(source).unwrap();
    for (kind, text) in [
        ("generator_expression", "test(tag) for tag in tags if tag"),
        ("comprehension_clause", "for tag in tags if tag"),
    ] {
        let start = source.find(text).unwrap() as u32;
        assert!(tree.nodes().iter().any(|node| {
            language.symbol_name(node.symbol) == Some(kind)
                && node.start_byte == start
                && node.end_byte == start + text.len() as u32
        }));
    }
    let source = "value = ~left & right ^ other | mask << shift\nproduct = left @ right\n";
    let tree = Parser::new(language).parse(source).unwrap();
    for (kind, text) in [
        ("unary", "~left"),
        ("bitwise_and", "~left & right"),
        ("bitwise_xor", "~left & right ^ other"),
        ("shift", "mask << shift"),
        ("product", "left @ right"),
    ] {
        let start = source.find(text).unwrap() as u32;
        assert!(
            tree.nodes().iter().any(|node| {
                language.symbol_name(node.symbol) == Some(kind)
                    && node.start_byte == start
                    && node.end_byte == start + text.len() as u32
            }),
            "missing {kind} node for {text}"
        );
    }
    for source in [
        "any(item for item in items,)\n",
        "call(item for item in items, other)\n",
        "values = [item for in items]\n",
        "for name, in :\n    pass\n",
        "callback = lambda:\n",
        "del\n",
        "value = 1__000\n",
        "value = 1_\n",
        "value = 01\n",
        "value = 0x_FF_\n",
        "value = r'odd\\'\n",
        "value = b'bytes' f'{text}'\n",
        "value = {**}",
        "value = {**changes: other}\n",
        "def values(source):\n    yield from\n",
        "value = ~\n",
        "value = left &\n",
        "value = left ^\n",
        "value = left |\n",
        "value = left <<\n",
        "value = left @\n",
    ] {
        native_accepts(source, false);
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source}");
        common::assert_tree(&tree);
    }
}
