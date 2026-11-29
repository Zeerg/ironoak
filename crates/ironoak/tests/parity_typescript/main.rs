use ironoak::{Edit, Language, Parser};

#[path = "../common/mod.rs"]
mod common;

#[test]
fn existing_source_retains_complete_tree() {
    let source = "const value = 1;\n";
    let tree = Parser::new(Language::typescript()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
}

#[test]
fn expressions_retain_full_trees_and_reparse() {
    let source = "const value = 1 + 2;\n";
    let mut parser = Parser::new(Language::typescript());
    let tree = parser.parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);

    let bad = "const value = 1 + ;\n";
    let malformed = Parser::new(Language::typescript()).parse(bad).unwrap();
    assert!(malformed.root().has_error(), "{}", malformed.sexp());
    common::assert_tree(&malformed);

    let old = "1 + 2";
    let new = "1 + 3";
    let start = source.find(old).unwrap();
    let changed = source.replacen(old, new, 1);
    let reparsed = parser
        .reparse(
            &changed,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + old.len()) as u32,
                new_end_byte: (start + new.len()) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::typescript()).parse(&changed).unwrap();
    assert!(!reparsed.root().has_error(), "{}", reparsed.sexp());
    assert_eq!(reparsed.nodes(), fresh.nodes());
    common::assert_tree(&reparsed);
}

#[test]
fn javascript_view_accepts_javascript_and_rejects_typescript_types() {
    let language = Language::javascript();
    let source = "const value = context?.req.header('content-type')?.split(';')[0].trim();\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);
    assert_eq!(tree.source(), source);
    let image = language.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();
    let image_tree = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), image_tree.nodes());
    common::assert_tree(&image_tree);

    let typed = Parser::new(language)
        .parse("const value: number = 42;\n")
        .unwrap();
    assert!(typed.root().has_error(), "{}", typed.sexp());
    common::assert_tree(&typed);
}

#[test]
fn javascript_view_inserts_semicolons_only_at_line_boundaries() {
    let language = Language::javascript();
    let source = "'use strict'\n\nvar express = require('../../');\n\nvar app = module.exports = express()\nvar value = 1 +\n 2\nvar continued = 3\n + 4\n";
    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.root().byte_range(), 0..source.len());
    common::assert_tree(&tree);

    let image = language.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();
    let image_tree = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), image_tree.nodes());
    common::assert_tree(&image_tree);

    let changed = source.replace("1 +", "3 +");
    let start = source.find('1').unwrap();
    let reparsed = parser
        .reparse(
            &changed,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + 1) as u32,
                new_end_byte: (start + 1) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(&changed).unwrap();
    assert!(!reparsed.root().has_error(), "{}", reparsed.sexp());
    assert_eq!(reparsed.nodes(), fresh.nodes());
    common::assert_tree(&reparsed);

    for malformed in [
        "\"use strict\" var value = 1",
        "var first = 1 var second = 2",
    ] {
        let rejected = Parser::new(language).parse(malformed).unwrap();
        assert!(rejected.root().has_error(), "{}", rejected.sexp());
        common::assert_tree(&rejected);
    }
}

#[test]
fn javascript_view_accepts_statement_list_line_terminator_trivia() {
    let language = Language::javascript();
    let inputs = [
        (
            include_str!(
                "../../../../artifacts/parity-corpus-inputs/javascript/03b21a30a2816ea44b6e6d7759d07c99790b06736a07ccd80674bf7f1c96b857.js"
            ),
            "a . b",
            "a . c",
            "postfix_expression",
        ),
        (
            include_str!(
                "../../../../artifacts/parity-corpus-inputs/javascript/1312fdee256d264c97df12408ec938b0d1f70905a31a9f8eba220cf56f12fb1c.js"
            ),
            "x = b ?? c()",
            "x = d ?? c()",
            "nullish_expression",
        ),
        (
            include_str!(
                "../../../../dataset/javascript/upstream/express/examples/hello-world/index.js"
            ),
            "Hello World",
            "Hello Rust!",
            "function_expression",
        ),
        (
            "\n/* leading comment */\n\nvar value = 1;\n",
            "value",
            "other",
            "postfix_expression",
        ),
    ];
    let image = language.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();

    for (source, old, new, expected_node) in inputs {
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_eq!(tree.root().byte_range(), 0..source.len());
        assert!(tree.sexp().contains(expected_node), "{}", tree.sexp());
        common::assert_tree(&tree);

        let image_tree = Parser::new(loaded.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), image_tree.nodes());
        common::assert_tree(&image_tree);

        let start = source.find(old).unwrap();
        let changed = source.replacen(old, new, 1);
        let reparsed = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: start as u32,
                    old_end_byte: (start + old.len()) as u32,
                    new_end_byte: (start + new.len()) as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert!(!reparsed.root().has_error(), "{}", reparsed.sexp());
        assert_eq!(reparsed.nodes(), fresh.nodes());
        common::assert_tree(&reparsed);
    }

    let express = inputs[2].0;
    let express_tree = Parser::new(language).parse(express).unwrap();
    assert!(express_tree.sexp().contains("if_statement"));

    for malformed in [
        "if (value)\n",
        "if (value)\nelse {}",
        "var first = 1 var second = 2",
        "'use strict' var value = 1",
        "const value: number = 42;\n",
    ] {
        let rejected = Parser::new(language).parse(malformed).unwrap();
        assert!(rejected.root().has_error(), "{}", rejected.sexp());
        common::assert_tree(&rejected);
    }
}

#[test]
fn javascript_view_preserves_semicolonless_express_function_trees() {
    let language = Language::javascript();
    let source = "var express = require('express')\nvar app = express()\napp.get('/', function (req, res) {\n  res.send('hello')\n})\napp.listen(3000)\n";
    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_eq!(tree.root().byte_range(), 0..source.len());
    assert!(
        tree.sexp().contains("function_expression"),
        "{}",
        tree.sexp()
    );
    assert!(tree.sexp().contains("statement_block"), "{}", tree.sexp());
    common::assert_tree(&tree);

    let image = language.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();
    let image_tree = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), image_tree.nodes());
    common::assert_tree(&image_tree);

    let changed = source.replace("hello", "world");
    let start = source.find("hello").unwrap();
    let reparsed = parser
        .reparse(
            &changed,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + 5) as u32,
                new_end_byte: (start + 5) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(&changed).unwrap();
    assert!(!reparsed.root().has_error(), "{}", reparsed.sexp());
    assert_eq!(reparsed.nodes(), fresh.nodes());
    common::assert_tree(&reparsed);
}

#[test]
fn javascript_view_accepts_multiline_object_property_trivia() {
    let language = Language::javascript();
    let source =
        include_str!("../../../../dataset/javascript/upstream/express/examples/auth/index.js");
    assert_eq!(source.len(), 3570);

    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    let errors: Vec<_> = tree
        .errors()
        .map(|node| {
            (
                node.kind().to_owned(),
                node.byte_range(),
                String::from_utf8_lossy(node.text()).into_owned(),
            )
        })
        .collect();
    assert!(!tree.root().has_error(), "parse errors: {errors:?}");
    assert_eq!(tree.root().byte_range(), 0..source.len());
    assert!(
        tree.sexp().contains("nonshorthand_property"),
        "{}",
        tree.sexp()
    );
    let property_start = source.find("resave: false").unwrap();
    let property = tree
        .root()
        .named_descendant_for_byte_range(property_start, property_start + "resave: false".len());
    assert_eq!(property.kind(), "nonshorthand_property");
    assert_eq!(
        property.byte_range(),
        property_start..property_start + "resave: false".len()
    );
    common::assert_tree(&tree);

    let throw_after_if = "if (err) throw err;\n  res.send(user);\n";
    let throw_tree = Parser::new(language).parse(throw_after_if).unwrap();
    assert!(!throw_tree.root().has_error(), "{}", throw_tree.sexp());
    common::assert_tree(&throw_tree);

    let return_after_if = "function callback(err) {\n  if (err) return fn(err);\n  next();\n}\n";
    let return_tree = Parser::new(language).parse(return_after_if).unwrap();
    assert!(!return_tree.root().has_error(), "{}", return_tree.sexp());
    common::assert_tree(&return_tree);

    let return_boundary = "function callback() {\n  return\n  value;\n}\n";
    let return_boundary_tree = Parser::new(language).parse(return_boundary).unwrap();
    assert!(
        !return_boundary_tree.root().has_error(),
        "{}",
        return_boundary_tree.sexp()
    );
    let return_start = return_boundary.find("return").unwrap();
    let value_start = return_boundary.find("value").unwrap();
    let return_node = return_boundary_tree
        .root()
        .named_descendant_for_byte_range(return_start, return_start + "return".len());
    assert_eq!(return_node.kind(), "return_statement");
    assert!(return_node.byte_range().end <= value_start);
    common::assert_tree(&return_boundary_tree);

    let image = language.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&image).unwrap();
    let image_tree = Parser::new(loaded.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), image_tree.nodes());
    common::assert_tree(&image_tree);

    let old = "resave: false";
    let new = "resave: true";
    let start = source.find(old).unwrap();
    let changed = source.replacen(old, new, 1);
    let reparsed = parser
        .reparse(
            &changed,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + old.len()) as u32,
                new_end_byte: (start + new.len()) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(&changed).unwrap();
    assert!(!reparsed.root().has_error(), "{}", reparsed.sexp());
    assert_eq!(reparsed.nodes(), fresh.nodes());
    common::assert_tree(&reparsed);

    let formatted = "var options = {\n  // first option\n  first: true,\n\n  second: false, // trailing comment\n};\n";
    let formatted_tree = Parser::new(language).parse(formatted).unwrap();
    assert!(
        !formatted_tree.root().has_error(),
        "{}",
        formatted_tree.sexp()
    );
    common::assert_tree(&formatted_tree);

    let empty_multiline = "var empty = {\n\n};\n";
    let empty_tree = Parser::new(language).parse(empty_multiline).unwrap();
    assert!(!empty_tree.root().has_error(), "{}", empty_tree.sexp());
    common::assert_tree(&empty_tree);

    let newline_before_comma = "var options = { first: true\n,\n second: false\n};\n";
    let comma_tree = Parser::new(language).parse(newline_before_comma).unwrap();
    assert!(!comma_tree.root().has_error(), "{}", comma_tree.sexp());
    common::assert_tree(&comma_tree);

    let malformed = "var options = {\n  first: true,\n  second: ,\n};\n";
    let malformed_tree = Parser::new(language).parse(malformed).unwrap();
    assert!(
        malformed_tree.root().has_error(),
        "{}",
        malformed_tree.sexp()
    );
    common::assert_tree(&malformed_tree);

    for malformed in ["if (err throw err;", "if (err) throw\nerr;"] {
        let malformed_tree = Parser::new(language).parse(malformed).unwrap();
        assert!(
            malformed_tree.root().has_error(),
            "{}",
            malformed_tree.sexp()
        );
        common::assert_tree(&malformed_tree);
    }
}

#[test]
fn typescript_computed_method_signatures_import_require_and_global_blocks() {
    let ts = Language::typescript();

    // 1. Computed method signatures in interfaces, type literals, and ambient/abstract classes.
    let computed_methods = r#"
interface Disposable {
    [Symbol.dispose](): void;
    [Symbol.asyncDispose]?(): PromiseLike<void>;
    [Symbol.iterator]<T>(): IterableIterator<T>;
}

type AsyncStream = {
    [Symbol.asyncIterator](): AsyncIterator<string>
};

declare class ChildProcess {
    [Symbol.dispose](): void;
    [Symbol.asyncDispose]?(): Promise<void>;
    [Symbol.iterator]<T>(): Iterator<T>;
}

class CustomStream {
    [Symbol.iterator]<T>(): Iterator<T> {
        return this as any;
    }
}
"#;
    let tree = Parser::new(ts).parse(computed_methods).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);

    // 2. CommonJS `import id = require("...")` and `export import id = require("...")`.
    let import_require = r#"
declare module "node:assert" {
    import assert = require("assert");
    export import events = require("node:events");
    export = assert;
}
"#;
    let tree = Parser::new(ts).parse(import_require).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);

    // 3. Ambient `global { ... }` blocks inside `declare module` without breaking ASI `id\n{ ... }`.
    let ambient_global = r#"
declare module "buffer" {
    global {
        interface BufferConstructor {
            alloc(size: number): Uint8Array;
        }
    }
}
const global = 1;
global
{
    const x = 2;
}
"#;
    let tree = Parser::new(ts).parse(ambient_global).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    common::assert_tree(&tree);

    // Ensure JS mode still rejects TypeScript-only `import x = require(...)` and `global { ... }`.
    let js = Language::javascript();
    for ts_only in [
        "import assert = require('assert');\n",
        "global { const x = 1; }\n",
    ] {
        let js_tree = Parser::new(js).parse(ts_only).unwrap();
        assert!(js_tree.root().has_error(), "JS accepted: {ts_only}");
        common::assert_tree(&js_tree);
    }
}
