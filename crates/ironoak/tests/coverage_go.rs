use ironoak::{Edit, Language, Parser};
use std::{
    io::Write,
    process::{Command, Stdio},
};

mod common;
use common::assert_tree;

#[test]
fn practical_go_syntax_matches_gofmt() {
    let forms = [
        "func f() {}",
        "var x int",
        "const x = 1",
        "type T int",
        "type S struct { x int }",
        "type I interface { M() error }",
        "type I interface { Close(); io.Reader; }",
        "import \"fmt\"",
        "func f(x int) int { return x }",
        "func f(int) {}",
        "func f(x ...int) {}",
        "func f() { x := 1; x++ }",
        "func f() { x += 1 }",
        "func f() { _ = 1 + 2*3 }",
        "func f() { _ = true && false || true }",
        "func f() { _ = 1 << 2 }",
        "func f() { _ = ^1 | 2 }",
        "func f() { _ = 1.25e-2 }",
        "func f() { _ = 0xff }",
        "func f() { _ = 0b1010 }",
        "func f() { _ = 'x' }",
        "func f() { _ = '\\n' }",
        "func f() { _ = `raw` }",
        "func f() { _ = []int{} }",
        "func f() { _ = [2]int{1, 2} }",
        "func f() { _ = map[string]int{\"a\": 1} }",
        "func f() { _ = struct{ x int }{x: 1} }",
        "func f() { _ = make([]int, 2) }",
        "func f() { _ = new(int) }",
        "func f() { _ = <-ch }",
        "func f() { ch <- 1 }",
        "func f() { _ = a[1:2] }",
        "func f() { _ = a[:2] }",
        "func f() { _ = a[1:] }",
        "func f() { _ = a[:] }",
        "func f() { _ = x.(int) }",
        "func f() { if x := 1; x > 0 {} }",
        "func f() { for i := 0; i < 3; i++ {} }",
        "func f() { for range xs {} }",
        "func f() { switch x := 1; x { case 1: break; default: } }",
        "func f() { select { case ch <- 1: default: } }",
        "func f() { defer f(); go f() }",
        "func f(x interface{}) { switch v := x.(type) { case int: _ = v; default: } }",
        "func f(x interface{}) { switch x.(type) { case string: } }",
        "func f(x interface{}) { switch x.(type) { case *types.Func, *types.Var: case nil: } }",
        "func f() { if _, err = g(); err != nil {} }",
        "func f() { _, err = g() }",
        "func f() { if x, y = g(); x != y {} }",
        "func f(r []rune) { r[0], r[1] = r[1], r[0] }",
        "func f() { defer func() { f() }() }",
        "func f() { var (x int; y = 2); const (a = 1; b = 2); type (T int) }",
        "func f() { _ = map[int][]string{} }",
        "func f() (int, error) { return 1, nil }",
        "type A struct{}; func (*A) f(); type B int; func (B) f(); func external();",
        "func f() { _ = []rune(\"text\") }",
        "func f() { for i, j := 0, 3; i < j; i, j = i+1, j-1 { _ = i } }",
        "func f() { for _, c := range []struct{ in, want string }{{\"Hello\", \"world\"},} { _ = c } }",
        "var images = map[string]*Image{\"go\": {\"Gopher\", \"url\"}, \"google\": {\"Logo\", \"url\"}}",
        "func f() { conf := types.Config{Importer: importer.Default()}; info := &types.Info{Defs: make(map[*ast.Ident]types.Object)} }",
        "func f() { h := &IndentHandler{out: out, mu: &sync.Mutex{}} }",
        "func f() { x := T{}; if y := (T{}); y.ok {} }",
    ];
    let lang = Language::go();
    for form in forms {
        let source = format!("package p\n{form}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {form:?}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        gofmt_accepts(&source, true);
    }
    for ty in ["int", "string", "bool", "[]byte", "map[string]int"] {
        let source = format!("package p\nfunc identity(x {ty}) {ty} {{ return x }}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected generated type {ty}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        gofmt_accepts(&source, true);
    }
}

#[test]
fn go_remaining_corpus_forms_have_exact_spans() {
    let language = Language::go();
    let cases = [
        (
            "package p\nfunc f() { _ = (*types.Package).Name }\n",
            [("selector_expression", "(*types.Package).Name"), ("", "")],
        ),
        (
            "package p\nfunc f() { <-sleep }\n",
            [
                ("expression_statement", "<-sleep"),
                ("unary_expression", "<-sleep"),
            ],
        ),
        (
            "package p\nfunc f(bufp *bytes.Buffer, buf []byte) { *bufp = buf }\n",
            [
                ("assignment_statement", "*bufp = buf"),
                ("unary_expression", "*bufp"),
            ],
        ),
    ];
    for (source, expected_nodes) in cases {
        let tree = Parser::new(language).parse(source).unwrap();
        assert!(!tree.root().has_error(), "rejected {source:?}");
        assert_tree(&tree);
        gofmt_accepts(source, true);
        for (kind, text) in expected_nodes {
            if kind.is_empty() {
                continue;
            }
            let start = source.find(text).unwrap() as u32;
            let node = tree
                .nodes()
                .iter()
                .find(|node| {
                    language.symbol_name(node.symbol) == Some(kind) && node.start_byte == start
                })
                .unwrap_or_else(|| panic!("missing exact {kind} node for {text:?}"));
            assert_eq!(
                &source[node.start_byte as usize..node.end_byte as usize],
                text
            );
        }
    }
}

#[test]
fn standalone_nested_blocks_match_gofmt_and_tree_spans() {
    let source = "package p\nfunc f() { { x := 1; _ = x } }\n";
    let language = Language::go();
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error(), "rejected {source:?}");
    assert_tree(&tree);
    gofmt_accepts(source, true);
    let text = "{ x := 1; _ = x }";
    let start = source.find(text).unwrap() as u32;
    let node = tree
        .nodes()
        .iter()
        .find(|node| language.symbol_name(node.symbol) == Some("block") && node.start_byte == start)
        .expect("missing nested block node");
    assert_eq!(
        &source[node.start_byte as usize..node.end_byte as usize],
        text
    );
}

#[test]
fn malformed_go_syntax_is_rejected() {
    let forms = [
        "func f( {}",
        "func f() { x := }",
        "func f() { return ( }",
        "var = 1",
        "func f() { if {} }",
        "func f() { for i := 0; i++ {} }",
        "func f() { switch { case: } }",
        "func f() { if x := T{}; x.ok {} }",
        "func f() { if T{} {} }",
        "func f() { select { case: } }",
        "func f() { _ = a[1:2:3:4] }",
        "func f() { _ = x.() }",
        "func f() { _ = 'ab' }",
        "func f() { _ = \"unterminated }",
        "func f() { x := 1; x + }",
        "func f() { defer 1 }",
        "func f() { go 1 }",
        "type T struct { x int",
        "func f() { _ = (1 }",
        "import (\"fmt\"",
        "func f() { _ = 0x }",
        "func f() { x := 1; ) }",
        "type (T)",
        "func f() { return 1, }",
        "func f() { x := ; }",
        "func f() { _ = f(,1) }",
        "package",
    ];
    let lang = Language::go();
    for form in forms {
        let source = format!("package p\n{form}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(tree.root().has_error(), "accepted {form:?}");
        assert_tree(&tree);
        gofmt_accepts(&source, false);
    }
}

#[test]
fn type_switch_cases_require_types() {
    let source = "package p\nfunc f(x interface{}) { switch x.(type) { case *types.Func, *types.Var:case nil: default: } }\n";
    let language = Language::go();
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(!tree.root().has_error(), "rejected {source:?}");
    assert_tree(&tree);
    gofmt_accepts(source, true);
    for (kind, text) in [
        ("type_switch_guard", "x.(type)"),
        ("type_switch_clause", "case *types.Func, *types.Var:"),
    ] {
        let start = source.find(text).unwrap() as u32;
        let node = tree
            .nodes()
            .iter()
            .find(|node| {
                language.symbol_name(node.symbol) == Some(kind) && node.start_byte == start
            })
            .unwrap_or_else(|| panic!("missing exact {kind} node for {text:?}"));
        assert_eq!(
            &source[node.start_byte as usize..node.end_byte as usize],
            text
        );
    }

    let source = "package p\nfunc f(x interface{}) { switch x.(type) { case 1: } }\n";
    let tree = Parser::new(language).parse(source).unwrap();
    assert!(tree.root().has_error(), "accepted integer type-switch case");
    assert_tree(&tree);
}

#[test]
fn newline_semicolons_match_gofmt() {
    let valid = [
        "package p\nvar (\n\tx int\n\ty = 2\n)\nfunc f() {\n\tx := 1\n\ty := 2\n\t_ = x + y\n\treturn\n}\n",
        "package p\nfunc f() {\n\t_ = 1 +\n\t\t2\n}\n",
        "package p\nfunc f() {\n\tx := 1 // line comment\n\t_ = x\n}\n",
        "package p\nvar (\n\tx int\n)\nfunc f() {}\n",
        "package p\nfunc f() {\n\treturn\n\tf()\n}\n",
        "package p\nfunc f() {\n\tswitch 1 {\n\tcase 1:\n\t\tbreak\n\tdefault:\n\t}\n}\n",
        "package p\nfunc f() { ; }\n",
    ];
    let lang = Language::go();
    for source in valid {
        let tree = Parser::new(lang).parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {source:?}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        gofmt_accepts(source, true);
    }

    let invalid = [
        "package p func f() {}\n",
        "package p\nfunc f() { x := 1 y := 2 }\n",
        "package p\nvar (x int y int)\n",
    ];
    for source in invalid {
        let tree = Parser::new(lang).parse(source).unwrap();
        assert!(tree.root().has_error(), "accepted {source:?}");
        assert_tree(&tree);
        gofmt_accepts(source, false);
    }

    let source = "package p\nfunc f() {\n\tx := 1\n\t_ = x\n}\n";
    let tree = Parser::new(lang).parse(source).unwrap();
    let newline_semicolons = tree
        .nodes()
        .iter()
        .filter(|node| lang.symbol_name(node.symbol) == Some("newline_semicolon"))
        .map(|node| {
            let text = &source[node.start_byte as usize..node.end_byte as usize];
            (node.start_byte, node.end_byte, text)
        })
        .collect::<Vec<_>>();
    assert_eq!(newline_semicolons.len(), 4);
    assert!(newline_semicolons.iter().all(|(_, _, text)| *text == "\n"));

    for replacement in [" // line comment\n", "\n\n"] {
        let offset = source.find("x := 1\n").unwrap() + "x := 1".len();
        let changed = source.replacen("x := 1\n", &format!("x := 1{replacement}"), 1);
        let edit = Edit {
            start_byte: offset as u32,
            old_end_byte: offset as u32 + 1,
            new_end_byte: (offset + replacement.len()) as u32,
        };
        let mut parser = Parser::new(lang);
        parser.parse(source).unwrap();
        let incremental = parser.reparse(&changed, edit).unwrap();
        let fresh = Parser::new(lang).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes());
        assert_tree(&incremental);
    }

    let commented = "package p\nfunc f() {\n\tx := 1 // note\n\t_ = x\n}\n";
    let start = commented.find("// note").unwrap();
    let end = commented.find("\n\t_ = x").unwrap() + 1;
    for offset in start..end {
        let changed = format!("{}{}", &commented[..offset], &commented[offset + 1..]);
        let edit = Edit {
            start_byte: offset as u32,
            old_end_byte: offset as u32 + 1,
            new_end_byte: offset as u32,
        };
        let mut parser = Parser::new(lang);
        parser.parse(commented).unwrap();
        let incremental = parser.reparse(&changed, edit).unwrap();
        let fresh = Parser::new(lang).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes(), "edit at byte {offset}");
        assert_tree(&incremental);
    }
}

#[test]
fn named_nodes_and_incremental_parse_match_fresh_tree() {
    let source = "package p\nfunc f() int { x := pkg.T{Field: 1}; return 1 + 2*3 }\n";
    let language = Language::go();
    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    for (kind, text) in [
        (
            "function_declaration",
            "func f() int { x := pkg.T{Field: 1}; return 1 + 2*3 }",
        ),
        ("named_composite_literal", "pkg.T{Field: 1}"),
    ] {
        let node = tree
            .nodes()
            .iter()
            .find(|n| language.symbol_name(n.symbol) == Some(kind))
            .unwrap();
        assert_eq!(
            &source[node.start_byte as usize..node.end_byte as usize],
            text
        );
    }
    let changed = source.replace("return 1", "return 10");
    let offset = source.find("return 1").unwrap() + "return ".len();
    let incremental = parser
        .reparse(
            &changed,
            Edit {
                start_byte: offset as u32,
                old_end_byte: offset as u32 + 1,
                new_end_byte: offset as u32 + 2,
            },
        )
        .unwrap();
    let fresh = Parser::new(language).parse(&changed).unwrap();
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert_tree(&incremental);
}

#[test]
fn go_binary_operator_precedence_has_expected_grouping() {
    let language = Language::go();
    for (expr, additive, multiplicative) in [
        (
            "a+b^c*d",
            &["a", "a+b", "a+b^c*d"][..],
            &["a", "b", "c", "c*d"][..],
        ),
        ("a&^b+c", &["a&^b", "a&^b+c"][..], &["a", "a&^b", "c"][..]),
    ] {
        let source = format!("package p\nfunc f() {{ _ = {expr} }}\n");
        let tree = Parser::new(language).parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {expr}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        let texts = |kind| {
            let mut spans = tree
                .nodes()
                .iter()
                .filter(|node| language.symbol_name(node.symbol) == Some(kind))
                .map(|node| &source[node.start_byte as usize..node.end_byte as usize])
                .collect::<Vec<_>>();
            spans.sort_unstable();
            spans
        };
        let mut want_additive = additive.to_vec();
        want_additive.sort_unstable();
        let mut want_multiplicative = multiplicative.to_vec();
        want_multiplicative.sort_unstable();
        assert_eq!(
            texts("additive_expression"),
            want_additive,
            "wrong additive grouping for {expr}"
        );
        assert_eq!(
            texts("multiplicative_expression"),
            want_multiplicative,
            "wrong multiplicative grouping for {expr}"
        );
        gofmt_accepts(&source, true);
    }
}

fn gofmt_accepts(source: &str, expected: bool) {
    let mut child = Command::new("gofmt")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.success(),
        expected,
        "gofmt disagreed for {source:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn go_parity_constructs_match_gofmt_and_roundtrip() {
    let forms = [
        // Array length expressions & 3-index slices
        "type a [2+2]int",
        "func f(e, s []int) { _ = e[:2:3]; _ = s[1:2:3] }",
        // Multi-identifier var/const & bare iota consts
        "var one, two = 1, 2",
        "var one, two uint64 = 1, 2",
        "var one, two uint64",
        "const one, two = 1, 2",
        "const one, two uint64 = 1, 2",
        "const (\n\tzero = iota\n\tone\n\ttwo\n)",
        // Go 1.13+ integer, float, hex-float, and imaginary literals
        "const (\n\ti1 = 4_2\n\ti2 = 0_600\n\ti3 = 0o600\n\ti4 = 0O600\n\ti5 = 0xBad_Face\n\ti6 = 0x_67_7a\n\tf1 = 1_5.\n\tf2 = 0.15e+0_2\n\tf3 = 0x1p-2\n\tf4 = 0x2.p10\n\tf5 = 0x1.Fp+0\n\tf6 = 0X.8p-0\n\tf7 = 0X_1FFFP-16\n\tc1 = 0i\n\tc2 = 0o123i\n\tc3 = 0xabci\n\tc4 = 0.i\n\tc5 = 2.71828i\n\tc6 = .12345E+5i\n\tc7 = 0x1p-2i\n)",
        // Unicode identifiers & rune escapes
        "const (\n\tα = 1\n\tΑ = 2\n\tµs = 3\n\tδ1 = 4\n\tΔΔΔ = 5\n\tω_omega = 6\n\tr1 = '\\u0000'\n\tr2 = '\\U0010FFFF'\n\tr3 = '\\x41'\n\tr4 = '\\077'\n\tr5 = 'α'\n)",
        // Interface type-set embeddings & recursive channels
        "type Embeddings interface {\n\tstruct{ f int }\n\t~struct{ f int }\n\t*struct{ f int }\n\tstruct{ f int } | ~struct{ f int }\n\tint | int8 | ~uint | ~uint8\n}",
        "type (\n\tc1 chan<- chan int\n\tc2 chan<- chan<- struct{}\n\tc3 chan<- <-chan int\n\tc4 chan (<-chan int)\n)",
        // Type aliases (grouped & generic) & nested generic types
        "type (\n\tA0 = int\n\tA1 = struct{}\n\tA2 = pkg.Value\n)",
        "type S struct {\n\tnormal Array[T]\n\tnested Array[Array[T]]\n}",
        "type G[T, U any, V interface{}, W Foo[Bar[T]]] struct{}",
        "func g1[A int|string, B ~int, C ~int|~string](a foo.Bar[int]) {}",
        "func g2() { a[b, c](d); a[b[c], d](e[f]); _ = Foo[float64, Bar[int]]{} }",
        // Variadic & parenthesized parameter types
        "type F func(int, ...*string) bool",
        "func f3(...bool) {}",
        "func (v *Value) ObjxMap(optionalDefault ...(Map)) Map { return optionalDefault[0] }",
        // Explicit type conversions & IIFE
        "func conv(c chan int, p unsafe.Pointer) {\n\t_ = map[string]int(nil)\n\t_ = []a.b(c)\n\t_ = ([]a.b)(c)\n\t_ = *(*[]byte)(p)\n\t_ = <-chan int(c)\n\t<-(chan int(c))\n\tfunc() { _ = c }()\n}",
        // Optional 3-part for clauses, labels at end of block, expression map keys
        "func loops(i int) {\n\tfor ; i < 10; i++ {}\n\tfor ;; { break }\n\tfor j, k := 0, 1; j < k; { j++ }\n\t{\n\tend_of_block:\n\t}\n\t_ = map[int]string{17: \"X\"}\n\t_ = map[*regexp.Regexp]string{regexp.MustCompile(\"^/old$\"): \"/new\"}\n}",
        // Multi-target compound assignment & deterministic if/for headers without ambiguity
        "func multi(a, b int, xs []int, tls bool) {\n\ta, b = b, a\n\tif tls {\n\t\tfor _, x := range xs {\n\t\t\t_ = x\n\t\t}\n\t}\n}",
        // Go stdlib idioms: string & composite literal indexing/slicing, brace map keys, predeclared identifiers
        "func lit_index(i int) {\n\t_ = \"0123456789abcdef\"[i&15]\n\t_ = \"abcdef\"[:3]\n\t_ = `raw`[1:]\n\t_ = [2]string{\"a\", \"b\"}[i]\n\t_ = []int{1, 2, 3}[:2]\n\t_ = struct{}{}.Foo\n\t_ = map[[2]int]bool{{0, 1}: true, {1, 2}: false}\n\t_ = new(**[3]int)\n\tif i != 0 && \"ab\"[0] == 'a' {\n\t\tfor ; ; []map[int]int{}[0][0] = 0 { break }\n\t}\n\treturn; ; ;\n}",
        // Predeclared true/false/nil as ordinary identifiers, embedded & unnamed generic types, Go 1.18+ constraints
        "const true = 0 == 0",
        "type Flags struct { true bool; *canonMap[int]; node[string]; Cache[string, errValue[int]] }",
        "func clone[P *T, T any](p P) P { return p }",
        "func appendString[Bytes []byte | string, C <-chan int | chan<- int](b Bytes, c C) Bytes { return b }",
        "func unnamedGen[A, B any](F[A, B], I[A]) {}",
        "type nameConstraints[T *net.IPNet | string, V net.IP | string] struct{}",
        "type ptrConstraint[P *struct{} | ~int] struct{}",
        "type arrConstraint[P [10]byte] struct{}",
        "type commaConstraint[P *int,] int",
        "type parenCommaConstraint[P (*int),] int",
        "func (x *(T7),) m4() {}",
    ];
    let lang = Language::go();
    let bytes = lang.to_bytes();
    let loaded = ironoak::PrecompiledGrammar::from_bytes(&bytes).unwrap();
    for form in forms {
        let source = format!("package p\n{form}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected {form:?}: {:?}",
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
        let reloaded = Parser::new(loaded.language()).parse(&source).unwrap();
        assert_eq!(tree.nodes(), reloaded.nodes(), "image mismatch on {form:?}");
        gofmt_accepts(&source, true);
    }

    // Multi-target compound assignment and 8-hex-digit \U syntax from upstream tree-sitter-go corpus
    for snippet in [
        "package p\nfunc main() { b, c += 2, 3 }\n",
        "package p\nconst r = '\\U01234567'\n",
    ] {
        let tree = Parser::new(lang).parse(snippet).unwrap();
        assert!(
            !tree.root().has_error(),
            "rejected upstream form {snippet:?}"
        );
        assert_tree(&tree);
    }

    // Additional malformed controls for new lexer/grammar rules
    for bad in [
        "const x = 0o",
        "const x = 0b",
        "const x = 0x1p",
        "const x = 'ab'",
        "const x = '\\u123'",
        "func f() { _ = a[1:2:3:4] }",
        "func f() { for i := 0; i++ {} }",
        "func f() { if T{} {} }",
        "func f() { if x := T{}; x.ok {} }",
    ] {
        let source = format!("package p\n{bad}\n");
        let tree = Parser::new(lang).parse(&source).unwrap();
        assert!(tree.root().has_error(), "accepted malformed {bad:?}");
        assert_tree(&tree);
        gofmt_accepts(&source, false);
    }
}
