use asast::{Edit, Language, Parser};
use std::io::Write;
use std::process::{Command, Stdio};

mod common;
use common::assert_tree;

const ORIGINAL: &str = include_str!("../../../grammars/python/corpus/valid.py");
// Representative import fragment adapted from ItsDangerous by Pallets (BSD-3-Clause).
const ITSDANGEROUS_INIT: &str = "from .encoding import base64_decode as base64_decode\nfrom .exc import BadData as BadData\nfrom .serializer import Serializer as Serializer\n";

fn native_accepts(source: &str, accepted: bool) {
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
    assert_eq!(
        child.wait().unwrap().success(),
        accepted,
        "native AST result for {source:?}"
    );
}

#[test]
fn original_fixture_and_common_forms_have_complete_trees() {
    let valid = [
        ORIGINAL,
        ITSDANGEROUS_INIT,
        "x = obj.attr\nobj.attr = value\n",
        "items[0] = value\n",
        "def f(x: int) -> str:\n    return str(x)\n",
        "@decorator\ndef f():\n    pass\n",
        "@factory(1)\nclass C(Base, metaclass=Meta):\n    pass\n",
        "async def f():\n    return await g()\n",
        "async for item in items:\n    pass\n",
        "async with lock as value:\n    pass\n",
        "with a as x, b as y:\n    pass\n",
        "try:\n    run()\nexcept ValueError as error:\n    pass\nfinally:\n    done()\n",
        "try:\n    run()\nexcept:\n    pass\n",
        "values = [x for x in items]\n",
        "values = [x for x in items if x > 0]\n",
        "mapping = {key: value for key in pairs}\n",
        "unique = {x for x in items}\n",
        "mapping = {'a': 1, 'b': 2}\n",
        "unique = {1, 2, 3}\n",
        "call(name=value, count=2)\n",
        "call(1, name=value)\n",
        "call(1,)\n",
        "call(name=value,)\n",
        "call(*items,)\n",
        "call(**mapping,)\n",
        "call(nested(1,), other(name=2,),)\n",
        "x = 0xCAFE + 0o755 + 0b101\n",
        "x = 1.25e-3 + 10\n",
        "x = -3 // 2 ** 2\n",
        "text = 'plain'\nother = \"escaped\\ntext\"\n",
        "def f(a=1, b: int=2):\n    return a + b\n",
        "a = b = value\n",
        "if ready:\n    first()\nelif wait:\n    second()\nelse:\n    third()\n",
        "for a in pairs:\n    continue\n",
        "assert value, 'message'\n",
        "from .encoding import base64_decode as base64_decode\n",
        "from . import helper\n",
        "from package.module import first, second as alias\n",
        "from . import first, second as alias\n",
        "def f(value: int | None, /, fallback=1, *args, **kwargs) -> int | None:\n    return value\n",
        "items[1:3] = values\npart = items[:3]\npart = items[1:]\n",
        "part = items[1:8:2]\nreverse = items[::-1]\n",
        "def protocol(value: t.Any, /, *args, **kwargs): ...\n",
        "def dumps(obj: t.Any, **kwargs: t.Any) -> str:\n    kwargs.setdefault('ensure_ascii', False)\n    return json.dumps(obj, **kwargs)\n",
        "item: int = 1\nmaybe: int | None = None\n",
        "self.name: str = value\n",
        "items[0]: int = value\n",
        "text = \"\"\"module documentation\nwith several lines\n\"\"\"\n",
        "raw = r'raw\\ntext'\nblob = b'bytes'\n",
        "joined = 'first' 'second'\njoined_bytes = b'first' b'second'\n",
        "one = (1,)\npair = (1, 2,)\n",
        "empty_tuple = ()\n",
        "hex_escape = b\"\\x00\\x7f\\xff\"\ntext_escape = \"\\x41\"\n",
        "raise Error('bad')\n",
        "result = (a + b) * c\n",
        "result = values[0].name\n",
        "result = call(a=1, b=2)\n",
        "choice = left if condition else right\n",
        "choice = left + middle if condition else right * tail\n",
        "choice = left if first else middle if second else right\n",
        "transform = lambda s: s.upper()\n",
        "data = {'x': [1, 2],}\n",
        "empty = {}\nempty_list = []\n",
        "yield value\n",
        "from package.module import name as alias\n",
        "import package as alias\n",
        "while condition:\n    break\nelse:\n    pass\n",
        "from package.module import (first, second as alias)\n",
        "def f(value=(1, 2), fallback=(None)):\n    return value\n",
        "def trailing(a, b,):\n    pass\n",
        "def trailing_slash(a, /,): ...\n",
        "def trailing_return(a, /, b=1, **kwargs,) -> int: ...\n",
        "def keyword_only(*, required: int, optional: str = 'x',): ...\n",
        "def mixed(value, *, required: int, optional=1,): ...\n",
        "def mixed_posonly(value, /, *, optional: int): ...\n",
        "def returns_pair(value):\n    return value, value + 1\n",
        "result = call(*items, 1, *more)\n",
        "first, second = values\n",
        "message = f'hello {name}'\n",
        "upper = F\"hello {name}\"\n",
        "message = f\"{{value}}: {value}\"\n",
        "message = f\"nested { {'name': 1} }\"\n",
        "message = f\"nested {f'{name}'}\"\n",
        "repr_value = f\"{value!r}\"\n",
        "str_value = f'{value!s}'\n",
        "ascii_value = f'{value!a}'\n",
    ];
    let mut parser = Parser::new(Language::python());
    for source in valid {
        let tree = parser.parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}\n{}", source, tree.sexp());
        assert_tree(&tree);
        native_accepts(source, true);
    }
    for literal in ["17", "2.5e-3", "0x2a", "0o755", "0b101"] {
        for expression in [format!("{literal} + 1"), format!("({literal}) * 2")] {
            let source = format!("result = {expression}\n");
            let tree = parser.parse(&source).unwrap();
            assert!(!tree.root().has_error(), "{source}\n{}", tree.sexp());
            assert_tree(&tree);
            native_accepts(&source, true);
        }
    }
}

#[test]
fn malformed_families_are_rejected_by_parser_and_python_ast() {
    let invalid = [
        "= value\n",
        "x =\n",
        "def f(:\n    pass\n",
        "def f()\n    pass\n",
        "if:\n    pass\n",
        "if x\n    pass\n",
        "for x items:\n    pass\n",
        "while x\n    pass\n",
        "raise from\n",
        "try:\n    pass\n",
        "try:\n    pass\nfinally\n    pass\n",
        "with:\n    pass\n",
        "async def f(:\n    pass\n",
        "@\ndef f():\n    pass\n",
        "x = [for x in y]\n",
        "x = [a for in y]\n",
        "x = {a: for a in b}\n",
        "x = {1, :2}\n",
        "f(a=)\n",
        "f(=a)\n",
        "x = 0x\n",
        "x = 1e+\n",
        "x = 'unterminated\n",
        "x = f'unterminated\n",
        "x = f\"{value\"\n",
        "x = f\"{}\"\n",
        "x = f\"raw\nline\"\n",
        "x = \"\\x\"\n",
        "x = \"\\x0\"\n",
        "x = \"\\xGG\"\n",
        "x = [1, 2\n",
        "x = (1, 2\n",
        "x = {1, 2\n",
        "x +=\n",
        "x = y =\n",
        "def f(x:)\n    pass\n",
        "class C(",
        "call(,)\n",
        "call(1,,2)\n",
        "call(1,,)\n",
        "mixed = 'text' b'bytes'\n",
        "mixed = b'bytes' 'text'\n",
        "x = lambda value:\n",
        "x = value if condition\n",
        "x = else value\n",
        "x = value else other\n",
        "def f(value, *,):\n    pass\n",
        "def f(value, *, **kwargs):\n    pass\n",
        "x = (1,,)\n",
        "x = (1, 2,,)\n",
        "x = (,)\n",
        "x = f'{value!q}'\n",
        "x = f'{value!!r}'\n",
        "def f(/):\n    pass\n",
        "def f(a, /, /):\n    pass\n",
        "def f(*args, /):\n    pass\n",
        "def f(*):\n    pass\n",
        "def f(*,):\n    pass\n",
        "def f(*,, name):\n    pass\n",
        "def f(,):\n    pass\n",
        "def f(a,,):\n    pass\n",
        "def f(a,,,):\n    pass\n",
        "call(): int = value\n",
    ];
    let mut parser = Parser::new(Language::python());
    for source in invalid {
        let tree = parser.parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted malformed input: {source:?}\n{}",
            tree.sexp()
        );
        assert_tree(&tree);
        native_accepts(source, false);
    }
}

#[test]
fn edit_reparse_matches_fresh_node_array_and_named_text_is_exact() {
    let source = "value = obj.member\n";
    let mut parser = Parser::new(Language::python());
    let first = parser.parse(source).unwrap();
    assert_tree(&first);
    let named = first.root().named_descendant_for_byte_range(8, 18);
    assert_eq!(named.kind(), "postfix");
    assert_eq!(named.text(), b"obj.member");
    let changed = "value = obj.member\nother = 0x2a\n";
    let reused = parser
        .reparse(
            changed,
            Edit {
                start_byte: source.len() as u32,
                old_end_byte: source.len() as u32,
                new_end_byte: changed.len() as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::python()).parse(changed).unwrap();
    assert_eq!(reused.nodes(), fresh.nodes());
    assert_tree(&reused);
    assert_tree(&fresh);
}

#[test]
fn formatted_strings_keep_expression_nodes() {
    for source in [
        "message = f\"hello {user.name}\"\n",
        "message = f\"{value + 1!r}\"\n",
        "message = f'{value!s}'\n",
        "message = f'{value!a}'\n",
    ] {
        let tree = Parser::new(Language::python()).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_tree(&tree);
        let mut nodes = Vec::new();
        let mut pending = vec![tree.root()];
        while let Some(node) = pending.pop() {
            pending.extend(node.children());
            nodes.push(node);
        }
        let field = nodes
            .iter()
            .find(|node| node.kind() == "formatted_field")
            .unwrap();
        assert!(nodes.iter().any(|node| {
            node.kind() == "identifier"
                && (node.text() == b"user" || node.text() == b"value")
                && std::iter::successors(node.parent(), |parent| parent.parent())
                    .any(|parent| parent.id() == field.id())
        }));
        if source.contains("+ 1!r") {
            assert!(nodes.iter().any(|node| {
                node.kind() == "sum"
                    && node.text() == b"value + 1"
                    && std::iter::successors(node.parent(), |parent| parent.parent())
                        .any(|parent| parent.id() == field.id())
            }));
        }
        native_accepts(source, true);
    }
}

#[test]
fn empty_tuple_expression_keeps_exact_range() {
    let source = "value = ()\n";
    let tree = Parser::new(Language::python()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_tree(&tree);
    let tuple = tree.root().named_descendant_for_byte_range(8, 10);
    assert_eq!(tuple.text(), b"()");
    native_accepts(source, true);
}
