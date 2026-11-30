use ironoak::{Edit, Language, Parser, PrecompiledGrammar};

mod common;
use common::assert_tree;

#[test]
fn expanded_grammars_keep_complete_trees_after_image_round_trips() {
    for (name, valid, malformed) in [
        ("json", "{\"values\":[1,true,null]}", "[1,,2]"),
        (
            "python",
            "@decorator\ndef f(value: int) -> str:\n    return f\"result {value + 1!r}\"\n",
            "def f(:\n",
        ),
        (
            "go",
            "package p\nfunc f(x int) int { return x + 1 }\n",
            "package p\nfunc f( {\n",
        ),
        (
            "c",
            "#pragma once\ntypedef int Count;\nCount value;\nint f(Count x) { return x + 1; }\n",
            "int x = ;",
        ),
        ("sql", "SELECT 1 + 2 * 3;", "SELECT FROM;"),
        (
            "html",
            "<script>if (a < b) value++;</script><p id=one>hello</p>",
            "<div>",
        ),
        (
            "toml",
            "[config]\nvalue = { enabled = true, list = [1, 2] }\n",
            "value = { list = [1,,2] }\n",
        ),
        (
            "hcl",
            "resource \"aws_vpc\" \"main\" {\n  cidr_block = \"10.0.0.0/16\"\n}\n",
            "resource \"aws_vpc\" \"main\" {\n  cidr_block =\n}\n",
        ),
        (
            "asm",
            ".text\nmain:\n    stp x29, x30, [sp, #-16]!\n    ret\n",
            "main:\n    mov x0, [sp\n",
        ),
        (
            "yaml",
            "name: CI\njobs:\n  test:\n    runs-on: [ubuntu-24.04]\n    if: ${{ github.ref == 'refs/heads/main' }}\n",
            "runs-on: [ubuntu-24.04\n",
        ),
        (
            "dockerfile",
            "FROM alpine:3.20 AS base\nRUN echo ok\n",
            "CMD [\"echo\", \"unterminated\"\n",
        ),
        ("ruby", "module M\n  def f(x) = x + 1\nend\n", "class M\n"),
        (
            "kotlin",
            "class Foo(val x: Int) { fun get() = \"$x\" }\n",
            "fun broken( {\n",
        ),
        (
            "swift",
            "struct Foo { func greet(_ s: String) -> String { \"Hi \\(s)\" } }\n",
            "func broken( {\n",
        ),
        (
            "bash",
            "if [ -n \"$HOME\" ]; then echo \"ok\"; fi\n",
            "if [ -n \"$HOME\" ; then\n",
        ),
        (
            "rust",
            "fn add(a: i32, b: i32) -> i32 { a + b }\n",
            "fn broken( {\n",
        ),
        (
            "typescript",
            "function add(a: number, b: number): number { return a + b; }\n",
            "function broken( {\n",
        ),
        (
            "javascript",
            "function add(a, b) { return a + b; }\n",
            "function broken( {\n",
        ),
        (
            "php",
            "<?php function add($a, $b) { return $a + $b; }\n",
            "<?php function broken( {\n",
        ),
        (
            "php_only",
            "function add($a, $b) { return $a + $b; }\n",
            "function broken( {\n",
        ),
        (
            "cpp",
            "namespace n { int add(int a, int b) { return a + b; } }\n",
            "int x = ;\n",
        ),
        (
            "java",
            "class A { int add(int a, int b) { return a + b; } }\n",
            "class A { int x = ; }\n",
        ),
        (
            "csharp",
            "class A { int Add(int a, int b) { return a + b; } }\n",
            "class A { int x = ; }\n",
        ),
    ] {
        let builtin = Language::by_name(name).unwrap();
        let image = builtin.to_bytes();
        let loaded = PrecompiledGrammar::from_bytes(&image).unwrap();
        let language = loaded.language();
        for (source, expected_error) in [(valid, false), (malformed, true)] {
            let original = Parser::new(builtin).parse(source).unwrap();
            let restored = Parser::new(language).parse(source).unwrap();
            assert_eq!(
                original.root().has_error(),
                expected_error,
                "{name}: {source}"
            );
            assert_eq!(original.nodes(), restored.nodes(), "{name}: {source}");
            assert_eq!(
                original.statistics(),
                restored.statistics(),
                "{name}: {source}"
            );
            assert_tree(&original);
            assert_tree(&restored);
        }

        let mut parser = Parser::new(language);
        parser.parse(valid).unwrap();
        let changed = format!("{valid}\n");
        let end = valid.len() as u32;
        let incremental = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: end,
                    old_end_byte: end,
                    new_end_byte: end + 1,
                },
            )
            .unwrap();
        let fresh = Parser::new(builtin).parse(&changed).unwrap();
        assert!(!incremental.root().has_error(), "{name}: {changed}");
        assert_eq!(incremental.nodes(), fresh.nodes(), "{name}: {changed}");
        assert_tree(&incremental);
    }
}
