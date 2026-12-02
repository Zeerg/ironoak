use ironoak::{Edit, Language, Limits, Parser, PrecompiledGrammar, Tree};
use std::io::Write;
use std::process::{Command, Stdio};

mod common;
use common::assert_tree;

fn clang_accepts(source: &str) -> bool {
    clang_output(source, false).status.success()
}

fn clang_output(source: &str, ast: bool) -> std::process::Output {
    clang_output_with_args(source, ast, &[])
}

fn clang_output_with_args(source: &str, ast: bool, args: &[&str]) -> std::process::Output {
    let mut command = Command::new("clang");
    command.args(["-std=c11", "-fsyntax-only", "-x", "c", "-"]);
    command.args(args);
    if ast {
        command.args(["-Xclang", "-ast-dump"]);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(if ast { Stdio::piped() } else { Stdio::null() })
        .stderr(Stdio::piped())
        .spawn()
        .expect("clang is required for C grammar coverage");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn assert_named_text(tree: &Tree<'_>, kind: &str, expected: &str) {
    let mut cursor = tree.root().walk();
    loop {
        let node = cursor.node();
        if node.kind() == kind && std::str::from_utf8(node.text()).unwrap() == expected {
            return;
        }
        assert!(
            cursor.step_preorder(),
            "missing {kind} with text {expected:?}"
        );
    }
}

fn assert_complete_edit(source: &str, named: &[(&str, &str)], old: &str, new: &str) {
    assert_ne!(old, new);
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let bytes = u32::try_from(source.len()).unwrap();
    let limits = Limits {
        nodes: bytes.saturating_mul(8).max(65_536),
        stack: 32_768,
        tokens: bytes.saturating_mul(4).max(65_536),
    };
    let mut parser = Parser::with_limits(language, limits);
    let tree = parser.parse(source).unwrap();
    assert_eq!(
        tree.statistics().errors,
        0,
        "{}B source: {:?}",
        source.len(),
        tree.errors()
            .take(4)
            .map(|node| node.byte_range())
            .collect::<Vec<_>>(),
    );
    assert_eq!(tree.source(), source);
    assert_tree(&tree);
    for &(kind, text) in named {
        assert_named_text(&tree, kind, text);
    }
    let loaded = Parser::with_limits(image.language(), limits)
        .parse(source)
        .unwrap();
    assert_eq!(tree.nodes(), loaded.nodes());
    assert_tree(&loaded);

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
    let fresh = Parser::with_limits(language, limits)
        .parse(&changed)
        .unwrap();
    assert_eq!(reparsed.statistics().errors, 0);
    assert_eq!(reparsed.nodes(), fresh.nodes());
    assert_eq!(reparsed.source(), changed);
    assert_tree(&reparsed);
}

#[test]
fn complete_project_inventory_keeps_sources_images_and_reparses() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dataset/c");
    let mut paths = std::collections::BTreeSet::new();
    let mut bytes = 0;
    for row in include_str!("../../../dataset/coverage/c-all.tsv")
        .lines()
        .filter(|row| row.starts_with("file\t"))
    {
        let mut fields = row.split('\t').skip(1);
        let path = fields.next().unwrap();
        let expected = fields.next().unwrap().parse::<usize>().unwrap();
        assert!(paths.insert(path), "duplicate project input: {path}");
        let source = std::fs::read_to_string(root.join(path)).unwrap();
        assert_eq!(source.len(), expected, "{path}");
        assert_complete_edit(&source, &[], "", "\n");
        bytes += source.len();
    }
    assert_eq!((paths.len(), bytes), (269, 3_158_614));
}

#[test]
fn conditional_plain_blocks_keep_shared_body_and_scopes() {
    assert_complete_edit(
        "typedef int T; int f(int a) { int x = 0;\n#ifdef CHOICE\nif (a) { x = 1; } else { int T = 2;\n#else\n{ int T = 3;\n#endif\nx += T; } T result = x; return result; }",
        &[(
            "conditional_plain_compound_statement",
            "{ int T = 2;\n#else\n{ int T = 3;\n#endif\nx += T; }",
        )],
        "CHOICE",
        "OTHER_CHOICE",
    );
    assert_complete_edit(
        include_str!("../../../dataset/c/upstream/libevent/test/tinytest.c"),
        &[("call_expression", "testcase_run_bare_(testcase)")],
        "NO_FORKING",
        "NO_OTHER_FORKING",
    );
    for source in [
        "int f(void) { { int x = 1; { return x; } }",
        "int f(void) {\n#ifdef CHOICE\n{ int x = 1;\n#endif\n{ return x; } }",
    ] {
        assert!(
            Parser::new(Language::c())
                .parse(source)
                .unwrap()
                .statistics()
                .errors
                > 0
        );
    }
}

#[test]
fn pointer_returning_typedefs_keep_names_and_complete_header() {
    for source in [
        "struct Result; typedef struct Result *(*Make)(int), *(*Other)(void *); Make make; Other other; int f(void) { return 1; }",
        "typedef int *const *(*Make)(void); Make make; int f(void) { return 1; }",
        "struct Result; typedef struct Result *(*Make)(void); Make global; int f(void) { int x = 1; { int Make = 2; x += Make; } Make local = global; return 1; }",
    ] {
        assert!(clang_accepts(source), "{source}");
        assert_complete_edit(
            source,
            &[("typedef_declarator_name", "Make")],
            "return 1",
            "return 2",
        );
    }
    assert_complete_edit(
        include_str!("../../../dataset/c/upstream/libevent/util-internal.h"),
        &[("typedef_declarator_name", "evdns_getaddrinfo_fn")],
        "EVUTIL_WEAKRAND_MAX",
        "EVUTIL_OTHER_WEAKRAND_MAX",
    );
    for source in [
        "typedef struct Result *(*Make)(void)",
        "typedef struct Result *(*)(void);",
        "typedef struct Result *(*Make(void);",
    ] {
        assert!(!clang_accepts(source), "{source}");
        assert!(
            Parser::new(Language::c())
                .parse(source)
                .unwrap()
                .statistics()
                .errors
                > 0,
            "{source}"
        );
    }
}

#[test]
fn conditional_if_header_fragments_keep_real_operands() {
    assert_complete_edit(
        "int f(int a, int b) {\n#ifdef CHOICE\nif ((a) &&\n#else\nif (\n#endif\nb) return 1; return 0; }",
        &[(
            "conditional_if_header",
            "if ((a) &&\n#else\nif (\n#endif\nb)",
        )],
        "CHOICE",
        "OTHER_CHOICE",
    );
    assert_complete_edit(
        include_str!("../../../dataset/c/upstream/libevent/test/regress.c"),
        &[("call_expression", "waitpid(pid, &status, WNOWAIT)")],
        "TEST_FORK_EXIT_SUCCESS",
        "TEST_FORK_OTHER_SUCCESS",
    );
}

#[test]
fn conditional_if_and_do_blocks_keep_bodies_and_scopes() {
    for (source, named, old, new) in [
        (
            "typedef int T; int f(void) { int x;\n#ifdef CHOICE\nif (1) { int T = 1;\n#else\nif (1) { int T = 2;\n#endif\nx = T; } T result = x; return result; }",
            &[][..],
            "CHOICE",
            "OTHER_CHOICE",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test/bench.c"),
            &[(
                "call_expression",
                "evutil_socketpair(AF_UNIX, SOCK_STREAM, 0, cp)",
            )][..],
            "USE_PIPES",
            "USE_OTHER_PIPES",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/sample/http-server.c"),
            &[("call_expression", "FindNextFileA(d, &ent)")][..],
            "S_ISDIR",
            "S_IS_OTHER_DIR",
        ),
    ] {
        assert_complete_edit(source, named, old, new);
    }
}

#[test]
fn initializer_directives_keep_all_entries_and_complete_sources() {
    for (source, old, new) in [
        (
            "int values[][1] = {\n#define ENTRY(x) x\n#ifdef FEATURE\n{1},\n#endif\n{2},\n#undef ENTRY\n{3}\n};",
            "ENTRY",
            "OTHER_ENTRY",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test/regress_buffer.c"),
            "END_OF_TESTCASES",
            "END_OF_OTHER_TESTCASES",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test/regress_main.c"),
            "END_OF_GROUPS",
            "END_OF_OTHER_GROUPS",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test/regress_ssl.c"),
            "END_OF_TESTCASES",
            "END_OF_OTHER_TESTCASES",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test/regress_thread.c"),
            "END_OF_TESTCASES",
            "END_OF_OTHER_TESTCASES",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test/regress_http.c"),
            "END_OF_TESTCASES",
            "END_OF_OTHER_TESTCASES",
        ),
    ] {
        assert_complete_edit(source, &[], old, new);
    }
}

#[test]
fn conditional_block_alternatives_keep_shared_body_and_scopes() {
    assert_complete_edit(
        "#define LOOP() for (i = 0; i < 1; ++i)\ntypedef int T; int f(void) { int i = 0;\n#ifdef CHOICE\nLOOP() {\nint T = 1;\n#else\nfor (i = 0; i < 1; ++i) {\nint T = 2;\n#endif\ni += T;\n}\nT result = i; return result; }",
        &[(
            "conditional_compound_statement",
            "{\nint T = 1;\n#else\nfor (i = 0; i < 1; ++i) {\nint T = 2;\n#endif\ni += T;\n}",
        )],
        "CHOICE",
        "OTHER_CHOICE",
    );
    assert_complete_edit(
        include_str!("../../../dataset/c/upstream/libevent/evmap.c"),
        &[("call_expression", "fn(base, fd, ctx, arg)")],
        "EVMAP_USE_HT",
        "EVMAP_OTHER_HT",
    );
    for source in [
        "int f(void) { { for (;;) { return 0; } }",
        "int f(void) {\n#if CHOICE\nfor (;;) {}\n#endif\n",
    ] {
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn global_function_pointer_prefixes_keep_complete_sources() {
    for (source, kind, text, old, new) in [
        (
            "typedef int T; void *(*make)(int) = 0; T CALL (*take)(T) = 0;",
            "ordinary_function_pointer_declarator",
            "(*make)(int) ",
            "make",
            "create",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/event.c"),
            "ordinary_function_pointer_declarator",
            "(*mm_malloc_fn_)(size_t sz) ",
            "EVENT__DISABLE_MM_REPLACEMENT",
            "EVENT__OTHER_MM_REPLACEMENT",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/evthread_win32.c"),
            "unresolved_declaration_modifier",
            "WINAPI",
            "WIN32_HAVE_CONDITION_VARIABLES",
            "WIN32_HAVE_OTHER_CONDITION_VARIABLES",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/evutil.c"),
            "ordinary_function_pointer_declarator",
            "(*volatile evutil_memset_volatile_)(void *, int, size_t) ",
            "LOOPBACK_S6",
            "LOOPBACK_S6_OTHER",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
}

#[test]
fn parenthesized_fields_and_function_pointer_parameters_keep_sources() {
    for (source, kind, text, old, new) in [
        (
            "struct S { int (field); }; void f(void (*)(int), void *(*make)(int), void *(*)(int));",
            "field_declarator",
            "(field)",
            "field",
            "other_field",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/evrpc-internal.h"),
            "field_declarator",
            "(requests)",
            "EVRPC_URI_PREFIX",
            "EVRPC_OTHER_PREFIX",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/include/event2/event.h"),
            "ordinary_function_pointer_declarator",
            "(*malloc_fn)(size_t sz)",
            "EV_FEATURE_ET",
            "EV_FEATURE_OTHER",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/include/event2/http.h"),
            "abstract_parameter_function_pointer_declarator",
            "(*)(enum evhttp_request_error, void *)",
            "EVHTTP_REQ_PATCH",
            "EVHTTP_REQ_OTHER",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/include/event2/rpc.h"),
            "abstract_parameter_function_pointer_declarator",
            "(*)(struct evrpc_req_generic*, void *)",
            "EVRPC_INPUT",
            "EVRPC_OTHER_INPUT",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/include/event2/event_compat.h"),
            "abstract_parameter_function_pointer_declarator",
            "(*)(evutil_socket_t, short, void *)",
            "evtimer_set",
            "evtimer_other_set",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
}

#[test]
fn conditional_statements_operator_arguments_and_cast_modifiers_keep_sources() {
    for (source, kind, text, old, new) in [
        (
            "int f(int a, int b) { return COMPARE(a, b, ==); }",
            "unresolved_operator_argument",
            "==",
            "COMPARE",
            "MATCH",
        ),
        (
            "typedef int T; int f(T* value) { return *(ATTR const T*)value; }",
            "unresolved_declaration_modifier",
            "ATTR",
            "ATTR",
            "OTHER_ATTR",
        ),
        (
            "int f(int value) {\n#ifdef FEATURE\nif (value) return 1; else\n#endif\nif (value) return 2; return 0; }",
            "return_statement",
            "return 2;",
            "FEATURE",
            "OTHER_FEATURE",
        ),
        (
            "int f(int value) { if (value) return 1;\n#ifdef FEATURE\nelse if (value) return 2;\n#endif\nelse return 0; }",
            "return_statement",
            "return 2;",
            "FEATURE",
            "OTHER_FEATURE",
        ),
        (
            include_str!("../../../dataset/c/upstream/cjson/tests/unity/src/unity.c"),
            "unresolved_declaration_modifier",
            "UNITY_PTR_ATTRIBUTE",
            "UNITY_DETAIL1_NAME",
            "UNITY_DETAIL3_NAME",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/bufferevent_ratelim.c"),
            "unresolved_operator_argument",
            "==",
            "EV_SSIZE_MAX",
            "EV_SSIZE_OTHER",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/epoll.c"),
            "return_statement",
            "return (0);",
            "MAX_EPOLL_TIMEOUT_MSEC",
            "MAX_EPOLL_TIMEOUT_OTHER",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    for source in [
        "int f(void) { return 1 ==; }",
        "int f(void) { return (static int)0; }",
    ] {
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn conditional_enumerators_and_object_macros_keep_complete_sources() {
    for (source, kind, text, old, new) in [
        (
            "typedef enum {\n#if FEATURE\nA = 1,\n#endif\nB = 2\n} T; T f(T value) { return value; }",
            "conditional_enumerator",
            "#if FEATURE\nA = 1",
            "value",
            "other",
        ),
        (
            "typedef int T; void f(ATTR const T* value); T result;",
            "unresolved_declaration_modifier",
            "ATTR",
            "value",
            "other",
        ),
        (
            include_str!("../../../dataset/c/upstream/cjson/tests/unity/src/unity_internals.h"),
            "enumerator",
            "UNITY_DISPLAY_STYLE_UNKNOWN",
            "UNITY_DISPLAY_STYLE_UNKNOWN",
            "UNITY_DISPLAY_STYLE_UNRESOLVED",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/test/tests/testparameterized.c"
            ),
            "unresolved_macro_statement",
            "EXPECT_ABORT_BEGIN",
            "test_TheseShouldAllPass",
            "test_TheseShouldRemainPassing",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    for source in [
        "void f(void) { int value = 0; value }",
        "void callback(void); void f(void) { if (1) callback() }",
    ] {
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn conditional_labels_keep_the_complete_buffer_source() {
    assert_complete_edit(
        "int f(int value) {\n#ifdef LABEL\ndone:\n#endif\nif (value) return 1; return 0; }",
        &[("conditional_label", "done:\n#endif\n")],
        "value",
        "other",
    );
    assert_complete_edit(
        include_str!("../../../dataset/c/upstream/libevent/buffer.c"),
        &[("conditional_label", "done:\n#endif\n")],
        "EVBUF_FS_DISABLE_LOCKING",
        "EVBUF_FS_OTHER_LOCKING",
    );
}

#[test]
fn wrapped_prototypes_and_macro_bodies_keep_real_parameters_and_bodies() {
    for (source, kind, text, old, new) in [
        (
            "typedef int T; int function WRAP((T T)); T value;",
            "unresolved_parameter_wrapper",
            "WRAP((T T))",
            "value",
            "other",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/WIN32-Code/getopt.c"),
            "unresolved_parameter_wrapper",
            "__P((char *))",
            "sccsid",
            "source_id",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/WIN32-Code/getopt_long.c"),
            "unresolved_parameter_wrapper",
            "__P((char *))",
            "optreset",
            "option_reset",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/extras/fixture/test/template_fixture_tests.c"
            ),
            "unresolved_macro_call",
            "TEST(mygroup, test1)",
            "test1",
            "test_one",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/examples/example_2/test/TestProductionCode.c"
            ),
            "unresolved_macro_call",
            "TEST(ProductionCode, FindFunction_WhichIsBroken_ShouldReturnZeroIfItemIsNotInList_WhichWorksEvenInOurBrokenCode)",
            "Counter",
            "CounterValue",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
}

#[test]
fn conditional_operands_initializers_and_tags_keep_complete_source() {
    for (source, kind, text, old, new) in [
        (
            "int values[] = {\n#if FIRST\n1,\n#endif\n2\n}; int f(void) { return call(0,\n#if FIRST\nFIRST |\n#endif\nLAST); }",
            "conditional_expression_fragment",
            "#if FIRST\nFIRST",
            "LAST",
            "FINAL",
        ),
        (
            "struct item\n#ifdef DOC\n{}\n#endif\n; HEAD(, item) queue; HEAD(items, item) another;",
            "macro_type_specifier",
            "HEAD(, item)",
            "another",
            "other",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/include/event2/buffer.h"),
            "conditional_struct_body",
            "#ifdef EVENT_IN_DOXYGEN_\n{}\n#endif\n",
            "evbuffer_ptr_set",
            "evbuffer_ptr_move",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/evbuffer-internal.h"),
            "macro_type_specifier",
            "LIST_HEAD(evbuffer_cb_queue, evbuffer_cb_entry)",
            "callbacks",
            "callback_queue",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
}

#[test]
fn unresolved_project_modifiers_keep_calls_declarations_and_full_bodies() {
    for (source, kind, text, old, new) in [
        (
            include_str!("../../../dataset/c/upstream/cjson/tests/minify_tests.c"),
            "unresolved_declaration_modifier",
            "CJSON_CDECL",
            "cjson_minify_should_not_overflow_buffer",
            "cjson_minify_should_not_overflow_storage",
        ),
        (
            include_str!("../../../dataset/c/upstream/cjson/tests/compare_tests.c"),
            "unresolved_type_specifier",
            "cJSON",
            "compare_from_string",
            "compare_source_strings",
        ),
        (
            include_str!("../../../dataset/c/upstream/cjson/cJSON.h"),
            "unresolved_declaration_modifier",
            "CJSON_CDECL",
            "malloc_fn",
            "allocate_fn",
        ),
        (
            "typedef missing_type alias; alias value;",
            "type_name",
            "alias",
            "value",
            "next",
        ),
        (
            "void test(void) { CHECK(1) CHECK(2) }",
            "unresolved_macro_statement",
            "CHECK(1)",
            "CHECK(1)",
            "CHECK(3)",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    for source in [
        "int API broken(,);",
        "API int broken(void) { return ; + ; }",
        "typedef missing_type ;",
        "void API broken(void) { call(,); }",
        "void callback(void); void test(void) { callback() }",
    ] {
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn continued_literals_and_macro_annotations_keep_full_project_trees() {
    for (source, kind, text, old, new) in [
        (
            include_str!("../../../dataset/c/upstream/cjson/tests/readme_examples.c"),
            "declarator_name",
            "json",
            "Awesome 4K",
            "Updated 4K",
        ),
        (
            include_str!("../../../dataset/c/upstream/cjson/tests/parse_examples.c"),
            "function_definition",
            "static void file_test1_should_be_parsed_and_printed(void)\n{\n    do_test(\"test1\");\n}",
            "file_test1_should_be_parsed_and_printed",
            "file_test1_should_keep_printed_source",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/test/testdata/testRunnerGeneratorSmall.c"
            ),
            "unresolved_macro_invocation",
            "TEST_FILE(\"some_file.c\")",
            "some_file.c",
            "other_file.c",
        ),
        (
            "const char *text = \"first\\\nsecond\"; int value = 1 \\\n+ 2;\n",
            "string_literal",
            "\"first\\\nsecond\"",
            "first",
            "other",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
}

#[test]
fn macro_declaration_invocations_keep_source_and_unknowns() {
    let source = "#define DECL(T) T value\nDECL(int);\n";
    assert!(clang_accepts(source));
    let tree = Parser::new(Language::c()).parse(source).unwrap();
    assert!(!tree.sexp().contains("declarator_name"));
    assert_complete_edit(
        source,
        &[
            ("unresolved_macro_invocation", "DECL(int);"),
            ("macro_type_argument", "int"),
        ],
        "DECL(int)",
        "DECL(char)",
    );
}

#[test]
fn unresolved_declaration_types_keep_complete_header_trees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for source in [
        "#include <stddef.h>\nsize_t count;\n",
        "#include <stdint.h>\nuint8_t byte;\n",
    ] {
        assert!(clang_accepts(source));
    }
    for (source, type_text) in [
        (
            include_str!("../../../dataset/c/examples/cjson-taskboard/include/task_file.h"),
            "TaskStatus",
        ),
        (
            include_str!("../../../dataset/c/examples/cjson-taskboard/include/task_json.h"),
            "TaskStatus",
        ),
        (
            include_str!("../../../dataset/c/examples/cjson-taskboard/include/task_store.h"),
            "size_t",
        ),
        ("#include <stddef.h>\nsize_t count;\n", "size_t"),
        ("#include <stdint.h>\nuint8_t byte;\n", "uint8_t"),
        ("widget_type value;\n", "widget_type"),
    ] {
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_eq!(tree.root().byte_range(), 0..source.len());
        assert_eq!(tree.source(), source);
        assert_tree(&tree);
        assert_named_text(&tree, "unresolved_type_specifier", type_text);

        let loaded = Parser::new(image.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), loaded.nodes());
        assert_tree(&loaded);

        let start = source.find(type_text).unwrap();
        let replacement = "replacement_type";
        let changed = source.replacen(type_text, replacement, 1);
        let reparsed = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: start as u32,
                    old_end_byte: (start + type_text.len()) as u32,
                    new_end_byte: (start + replacement.len()) as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert_eq!(reparsed.statistics().errors, 0, "{}", reparsed.sexp());
        assert_eq!(reparsed.nodes(), fresh.nodes());
        assert_tree(&reparsed);
    }

    for source in ["widget_type value = ;", "struct Box { widget_type; };"] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn hyphenated_include_names_keep_complete_source_trees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let directive = "#include <event2/event-config.h>";
    for (source, bytes) in [
        (
            include_str!("../../../dataset/c/upstream/libevent/sample/signal-test.c"),
            1380,
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/sample/time-test.c"),
            2217,
        ),
    ] {
        assert_eq!(source.len(), bytes);
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
        assert_eq!(tree.root().byte_range(), 0..source.len());
        assert_eq!(tree.source(), source);
        assert_tree(&tree);
        assert_named_text(&tree, "preproc_include", directive);
        let header = "event2/event-config.h";
        let header_start = source.find(header).unwrap();
        assert_eq!(
            tree.nodes()
                .iter()
                .filter(|node| language.symbol_name(node.symbol) == Some("-"))
                .filter(|node| node.start_byte as usize == header_start + "event2/event".len())
                .count(),
            1,
        );

        let loaded = Parser::new(image.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), loaded.nodes());
        assert_tree(&loaded);

        let replacement = "event2/event-parser-config.h";
        let changed = source.replacen(header, replacement, 1);
        let reparsed = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: header_start as u32,
                    old_end_byte: (header_start + header.len()) as u32,
                    new_end_byte: (header_start + replacement.len()) as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert_eq!(reparsed.statistics().errors, 0, "{}", reparsed.sexp());
        assert_eq!(reparsed.nodes(), fresh.nodes());
        assert_tree(&reparsed);
        assert_named_text(
            &reparsed,
            "preproc_include",
            "#include <event2/event-parser-config.h>",
        );
    }

    let source = "int f(int a, int b, int c) { return a < b - c && c > a; }";
    assert!(clang_accepts(source));
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
    assert_named_text(&tree, "relational_expression", "a < b - c");
    assert_named_text(&tree, "relational_expression", "c > a");
    assert_tree(&tree);
    for source in [
        "#include <event2/event-config.h\n",
        "#include <>\n",
        "#include <event2/event-config.h\nint value;\n",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn unresolved_cast_descriptors_keep_complete_source_trees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for (source, bytes, cast_text, type_text) in [
        (
            include_str!("../../../dataset/c/examples/log-query/src/log_record.c"),
            4759,
            "(LogLevel)i",
            "LogLevel",
        ),
        (
            include_str!("../../../dataset/c/examples/cjson-taskboard/src/task_json.c"),
            6368,
            "(size_t)1U",
            "size_t",
        ),
    ] {
        assert_eq!(source.len(), bytes);
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{}", tree.sexp());
        assert_eq!(tree.root().byte_range(), 0..source.len());
        assert_eq!(tree.source(), source);
        assert_tree(&tree);
        assert_named_text(&tree, "cast_expression", cast_text);
        assert_named_text(&tree, "type_descriptor", type_text);
        assert_named_text(&tree, "unresolved_type_specifier", type_text);

        let loaded = Parser::new(image.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), loaded.nodes());
        assert_tree(&loaded);

        let start = source.find(cast_text).unwrap() + 1;
        let replacement = "replacement_type";
        let changed_cast = cast_text.replacen(type_text, replacement, 1);
        let changed = source.replacen(cast_text, &changed_cast, 1);
        let reparsed = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: start as u32,
                    old_end_byte: (start + type_text.len()) as u32,
                    new_end_byte: (start + replacement.len()) as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert_eq!(reparsed.statistics().errors, 0, "{}", reparsed.sexp());
        assert_eq!(reparsed.nodes(), fresh.nodes());
        assert_tree(&reparsed);
        assert_named_text(&reparsed, "cast_expression", &changed_cast);
    }
    for source in [
        "int f(int value) { return (widget_type)value; }",
        "int f(void *value) { return (widget_type *)value != 0; }",
        "int f(void) { return (widget_type){1}; }",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_named_text(&tree, "unresolved_type_specifier", "widget_type");
        assert_tree(&tree);
    }
}

#[test]
fn arc4random_full_source_keeps_names_images_and_reparses() {
    let source = include_str!("../../../dataset/c/upstream/libevent/arc4random.c");
    assert_eq!(source.len(), 12621);
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let mut parser = Parser::new(language);
    let tree = parser.parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0);
    assert_eq!(tree.root().byte_range(), 0..source.len());
    assert_eq!(tree.source(), source);
    assert_tree(&tree);
    assert_named_text(&tree, "cast_expression", "(ssize_t)numread");

    let loaded = Parser::new(image.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), loaded.nodes());
    assert_tree(&loaded);

    let old = "0xffffffffUL";
    let new = "0xfffffffeUL";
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
    assert_eq!(reparsed.statistics().errors, 0);
    assert_eq!(reparsed.nodes(), fresh.nodes());
    assert_eq!(reparsed.source(), changed);
    assert_tree(&reparsed);
}

#[test]
fn typedef_casts_and_scope_match_clang_ast() {
    let language = Language::c();
    for (source, casts) in [
        (
            "typedef int Count; int f(int *value) { return (Count) *value; }",
            &["(Count) *value"][..],
        ),
        (
            "typedef int small; int f(int *value) { return (small)*value; }",
            &["(small)*value"][..],
        ),
        (
            "int Count; int f(int value) { return (Count)*value; }",
            &[][..],
        ),
        (
            "int Count(int value) { return value; } int f(int value) { return Count(value); }",
            &[][..],
        ),
        (
            "typedef int Count; int f(int Count, int value) { return (Count)*value; } Count g(Count value) { return (Count)value; }",
            &["(Count)value"][..],
        ),
        (
            "typedef int Count; int declared(int Count); Count g(Count value) { return (Count)value; }",
            &["(Count)value"][..],
        ),
        (
            "typedef int Count; int f(int value) { int Count = (Count)*value; return Count; }",
            &[][..],
        ),
        (
            "typedef int Count; int f(int *value) { { int Count = 2; int result = (Count) * *value; } return (Count) *value; }",
            &["(Count) *value"][..],
        ),
        (
            "typedef int Count; typedef Count (*Callback)(Count); Count f(Count value) { Callback cb = 0; return (Count)value; }",
            &["(Count)value"][..],
        ),
        (
            "typedef int T; int f(void) { int (*T)(T) = 0; return T == 0; }",
            &[][..],
        ),
        (
            "typedef int T; int f(void) { for (int T = 0; T < 1; T++) { } T value = 1; return (T)value; }",
            &["(T)value"][..],
        ),
        (
            "typedef int T; struct T { int T; }; T f(T value) { struct T box = {.T = 1}; goto T; T: return (T)(box.T + value); }",
            &["(T)(box.T + value)"][..],
        ),
        (
            "typedef long T; int f(void) { enum { T = sizeof(T) }; return (T) * 2; }",
            &[][..],
        ),
        (
            "typedef long T; int f(void) { int T[sizeof(T)]; return sizeof(T); }",
            &[][..],
        ),
        (
            "typedef int size_t; int f(int value) { int size_t = value; return (size_t)*value; }",
            &[][..],
        ),
        (
            "_Bool flag; typedef int bool; int f(int value) { int bool = value; return (bool)*value + flag; }",
            &[][..],
        ),
        (
            "int small = 2; int f(int value) { { typedef int small; value = (small)value; } return (small)*value; }",
            &["(small)value"][..],
        ),
        (
            "typedef int T; int f(int value) { switch (value) { case 0: { int T = 1; value = (T)*value; break; } default: break; } return (T)value; }",
            &["(T)value"][..],
        ),
        (
            "typedef int T;\n# if T\n# error 7 + \"unused\"\n# endif\nT f(T value) { return (T)value; }",
            &["(T)value"][..],
        ),
    ] {
        let native = clang_output(source, true);
        assert!(
            native.status.success(),
            "{}: {}",
            source,
            String::from_utf8_lossy(&native.stderr)
        );
        let native_ast = String::from_utf8(native.stdout).unwrap();
        assert_eq!(
            native_ast.matches("CStyleCastExpr").count(),
            casts.len(),
            "{source}"
        );
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
        assert_eq!(
            tree.nodes()
                .iter()
                .filter(|n| language.symbol_name(n.symbol) == Some("cast_expression"))
                .count(),
            casts.len(),
            "{source}: {}",
            tree.sexp()
        );
        for text in casts {
            assert_named_text(&tree, "cast_expression", text);
        }
        if source.contains("int T[sizeof(T)]") || source.contains("enum { T = sizeof(T)") {
            let start = source.find("sizeof(T)").unwrap() + "sizeof(".len();
            assert!(
                tree.nodes().iter().any(|n| language.symbol_name(n.symbol)
                    == Some("type_descriptor")
                    && n.start_byte as usize == start
                    && n.end_byte as usize == start + 1),
                "wrong declaration visibility: {}",
                tree.sexp()
            );
        }
    }
}

#[test]
fn typedef_edits_rebuild_names_and_preserve_complete_image_trees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    let prefix = "typedef int Count; int f(int value) { ";
    let suffix = "return (Count)(value); }";
    let shadow = "int (*Count)(int) = 0; ";
    let source = format!("{prefix}{suffix}");
    let changed = format!("{prefix}{shadow}{suffix}");
    for text in [&source, &changed] {
        assert!(clang_accepts(text));
    }
    let mut parser = Parser::new(language);
    let initial = parser.parse(&source).unwrap();
    assert_eq!(initial.statistics().errors, 0, "{}", initial.sexp());
    assert_named_text(&initial, "cast_expression", "(Count)(value)");
    let start = prefix.len() as u32;
    let mut previous = source.clone();
    for (text, edit) in [
        (
            changed.clone(),
            Edit {
                start_byte: start,
                old_end_byte: start,
                new_end_byte: start + shadow.len() as u32,
            },
        ),
        (
            source.clone(),
            Edit {
                start_byte: start,
                old_end_byte: start + shadow.len() as u32,
                new_end_byte: start,
            },
        ),
        (
            source.replace("Count", "small"),
            Edit {
                start_byte: 0,
                old_end_byte: source.len() as u32,
                new_end_byte: source.replace("Count", "small").len() as u32,
            },
        ),
    ] {
        assert!(clang_accepts(&text));
        let actual = parser.reparse(&text, edit).unwrap();
        let fresh = Parser::new(language).parse(&text).unwrap();
        let loaded = Parser::new(image.language()).parse(&text).unwrap();
        assert_eq!(actual.statistics().errors, 0, "{text}: {}", actual.sexp());
        assert_eq!(actual.nodes(), fresh.nodes());
        assert_eq!(actual.nodes(), loaded.nodes());
        assert_eq!(fresh.statistics(), loaded.statistics());
        assert_eq!(actual.root().id(), fresh.root().id());
        assert_tree(&actual);
        if edit.start_byte > 0 {
            // ABI4 retries rebuild lexer and name state without the token cache.
            assert_eq!(actual.statistics().reused_tokens, 0, "{previous} -> {text}");
        }
        previous = text;
    }
}

#[test]
fn recursive_arrays_and_designators_keep_complete_subtrees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for (source, kind, text) in [
        (
            "int grid[2][3] = {{1,2,3},{4,5,6}};",
            "initializer_list",
            "{4,5,6}",
        ),
        (
            "struct S { int a; int b; }; struct S values[2] = {[1] = {3, 4}, [0] = {1, 2}};",
            "initializer_item",
            "[1] = {3, 4}",
        ),
        (
            "struct P { int values[2]; }; struct P table[2] = {[1].values[0] = 3};",
            "initializer_item",
            "[1].values[0] = 3",
        ),
        (
            "int values[13] = {[1 ... 5] = 9, [6 ... 7] = 2};",
            "range_designator",
            "[1 ... 5]",
        ),
    ] {
        assert!(clang_accepts(source));
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_named_text(&tree, kind, text);
        assert_tree(&tree);
        assert_eq!(
            tree.nodes(),
            Parser::new(image.language()).parse(source).unwrap().nodes()
        );
        let start = source.find('3').unwrap() as u32;
        let changed = source.replacen('3', "8", 1);
        assert!(clang_accepts(&changed));
        let actual = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: start,
                    old_end_byte: start + 1,
                    new_end_byte: start + 1,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        let loaded = Parser::new(image.language()).parse(&changed).unwrap();
        assert_eq!(actual.statistics().errors, 0, "{}", actual.sexp());
        assert_eq!(actual.nodes(), fresh.nodes());
        assert_eq!(actual.nodes(), loaded.nodes());
        assert_eq!(fresh.statistics(), loaded.statistics());
        assert_eq!(actual.statistics().reused_tokens, 0);
        assert_tree(&actual);
    }
}

#[test]
fn switch_labels_preserve_else_binding_and_reparse() {
    let language = Language::c();
    for (source, kind, text) in [
        (
            "int f(int x) { switch (x) case 0: return 1; return 0; }",
            "switch_statement",
            "switch (x) case 0: return 1;",
        ),
        (
            "int f(int n) { int x = 0; switch (n) { case 0: do { x++; case 1: x++; } while (--n > 0); } return x; }",
            "case_statement",
            "case 0: do { x++; case 1: x++; } while (--n > 0);",
        ),
        (
            "int f(int x) { if (x) switch (x) case 1: if (x > 1) return 2; else return 3; else return 4; return 0; }",
            "switch_statement",
            "switch (x) case 1: if (x > 1) return 2; else return 3;",
        ),
        (
            "int f(int x, int y) { if (x) do if (y) x++; while (x < 2); else x--; return x; }",
            "if_statement",
            "if (x) do if (y) x++; while (x < 2); else x--;",
        ),
    ] {
        assert!(clang_accepts(source));
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_named_text(&tree, kind, text);
        if source.contains("else return 4;") {
            assert_named_text(&tree, "if_statement", "if (x > 1) return 2; else return 3;");
        }
        assert_tree(&tree);
        let changed = format!("{source}\n");
        let actual = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: source.len() as u32,
                    old_end_byte: source.len() as u32,
                    new_end_byte: changed.len() as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert_eq!(actual.nodes(), fresh.nodes());
        assert_eq!(actual.root().id(), fresh.root().id());
        assert_tree(&actual);
    }
}

#[test]
fn macro_replacement_tokens_keep_source_spans_and_reparse() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for (source, definition) in [
        (
            "#define ADD(X, Y) (X + Y)\nint main(void) { return ADD(1, 2) - 3; }\n",
            "#define ADD(X, Y) (X + Y)",
        ),
        (
            "#define CAT(a,b) a ## b\nint main(void) { int xy = 1; return CAT(x,y); }\n",
            "#define CAT(a,b) a ## b",
        ),
        (
            "# define STR(x) #x\nchar *text = STR(hello);\n",
            "# define STR(x) #x",
        ),
        (
            "#define GATHER(...) call(__VA_ARGS__)\nint call(int, ...); int f(void) { return GATHER(1, 2); }\n",
            "#define GATHER(...) call(__VA_ARGS__)",
        ),
        (
            "#define VALUE (1 + \\\n2)\nint f(void) { return VALUE; }\n",
            "#define VALUE (1 + \\\n2)",
        ),
        ("#define EMPTY", "#define EMPTY"),
        (
            "#\x0bdefine VALUE 1\x0c+\x0b2\nint f(void) { return VALUE; }\n",
            "#\x0bdefine VALUE 1\x0c+\x0b2",
        ),
    ] {
        assert!(clang_accepts(source), "{source}");
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_named_text(&tree, "preproc_def", definition);
        assert_tree(&tree);
        assert_eq!(
            tree.nodes(),
            Parser::new(image.language()).parse(source).unwrap().nodes()
        );
        let changed = format!("{source}\n");
        let actual = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: source.len() as u32,
                    old_end_byte: source.len() as u32,
                    new_end_byte: changed.len() as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert_eq!(actual.statistics().errors, 0, "{}", actual.sexp());
        assert_eq!(actual.nodes(), fresh.nodes());
        assert_eq!(actual.root().id(), fresh.root().id());
        assert_tree(&actual);
    }
}

#[test]
fn block_directives_and_generic_selections_keep_subtrees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for (source, kind, text) in [
        (
            "int f(int x) {\n#if FLAG\nreturn x;\n#else\nreturn x + 1;\n#endif\n}",
            "preproc_conditional",
            "#if FLAG",
        ),
        (
            "struct S {\n#if FLAG\nint x;\n#else\nlong x;\n#endif\n};",
            "preproc_conditional",
            "#if FLAG",
        ),
        (
            "int f(int x) { return _Generic(x, int: 1, default: 2); }",
            "generic_selection",
            "_Generic(x, int: 1, default: 2)",
        ),
        (
            "int f(int x) { return _Generic(x, int[4]: 1, int *: 2, default: 3); }",
            "generic_association",
            "int[4]: 1",
        ),
    ] {
        assert!(clang_accepts(source), "{source}");
        let mut parser = Parser::new(language);
        let tree = parser.parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_named_text(&tree, kind, text);
        assert_tree(&tree);
        assert_eq!(
            tree.nodes(),
            Parser::new(image.language()).parse(source).unwrap().nodes()
        );
        let changed = format!("{source}\n");
        let actual = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: source.len() as u32,
                    old_end_byte: source.len() as u32,
                    new_end_byte: changed.len() as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse(&changed).unwrap();
        assert_eq!(actual.statistics().errors, 0, "{}", actual.sexp());
        assert_eq!(actual.nodes(), fresh.nodes());
        assert_eq!(actual.root().id(), fresh.root().id());
        assert_tree(&actual);
    }
}

#[test]
fn valid_c11_snippets_match_clang_and_have_complete_trees() {
    let mut cases = vec![
        include_str!("../../../grammars/c/corpus/valid.c").to_owned(),
        "int\x0cvalue;\x0bint f(void) { return value; }".into(),
        "int main(void) { int a = 1; return a < 2; }".into(),
        "int main(void) { int a = 1; return a > 0; }".into(),
        "int main(void) { int a = 1; return a <= 2; }".into(),
        "int main(void) { int a = 1; return a >= 0; }".into(),
        "int main(void) { return (1 + 2 * 3); }".into(),
        "int main(void) { int a = 1; a += 2; return a; }".into(),
        "int main(void) { int a = 5; a -= 2; return a; }".into(),
        "int main(void) { int a = 5; a *= 2; return a; }".into(),
        "int main(void) { int a = 8; a /= 2; return a; }".into(),
        "int main(void) { int a = 8; a %= 3; return a; }".into(),
        "int main(void) { int a = 1; return a == 1; }".into(),
        "int main(void) { int a = 1; return a != 2; }".into(),
        "int main(void) { int a = 1; return a && 2; }".into(),
        "int main(void) { int a = 0; return a || 2; }".into(),
        "int main(void) { int a = 1; return a & 3; }".into(),
        "int main(void) { int a = 1; return a | 2; }".into(),
        "int main(void) { int a = 1; return a ^ 2; }".into(),
        "int main(void) { int a = 1; return a << 2; }".into(),
        "int main(void) { int a = 8; return a >> 2; }".into(),
        "int main(void) { int a = 1; return a ? 2 : 3; }".into(),
        "int main(void) { int a = 0; if (a) return 1; else return 0; }".into(),
        "int main(void) { int a = 0; while (a < 1) { a++; } return a; }".into(),
        "int main(void) { int a = 0; do { a++; } while (a < 1); return a; }".into(),
        "int main(void) { int a = 0; int b = 0; for (; a < 2; a++, b++) ; return b; }".into(),
        "int main(void) { int a = 0; int b = 0; return (a++, b++); }".into(),
        "int f(const char **s, const volatile unsigned long *count) { return **s + (int)*count; }".into(),
        "void myprintf(const char *format, ...);".into(),
        "int sum(int count, ...) { return count; }".into(),
        "void use_context(void *context) { (void)context; }".into(),
        "typedef unsigned long word; int identity(word value) { return (int)value; }".into(),
        "typedef int word; struct S { word value; word *pointer; };".into(),
        "typedef int word; int local(void) { word value = 1; return value; }".into(),
        "typedef int word; word global;".into(),
        "#pragma GCC visibility push(default)\ntypedef int word;\nword global;\n".into(),
        "#define FLAG 1".into(),
        "#define NO_MAIN\nint value;\n".into(),
        "#define VALUE \\\n1\nint value;\n".into(),
        "#pragma GCC \\\nvisibility push(default)\nint value;\n".into(),
        "signed char d; signed short int s; signed long int l; unsigned long long int u;".into(),
        "int f(signed char c, signed long int n, const void *context) { return c + (int)n + (context != 0); }".into(),
        "typedef int (*fptr)(int);".into(),
        "typedef unsigned long size_t; size_t count;".into(),
        "typedef unsigned char uint8_t; uint8_t byte;".into(),
        "enum efoo; union ufoo; struct S { int (*fmember)(enum efoo x); };".into(),
        "struct S { int value; }; int f(void) { return ((struct S){1}).value + ((int){2}) + ((int[2]){3, 4})[0]; }".into(),
        "int f(void) { return ({ int i = 1; while (i < 2) i++; i; }); }".into(),
        "#if 0\n#error\n#endif\n#if 0\n#error fail message\n#endif\n#if 0\n#error \"ignored message\"\n#endif\nint after_error;\n".into(),
        include_str!("../../../grammars/c/corpus/regressions/c_testsuite_ordinary_forms.c").into(),
        "struct Hfa { float a, b, c, d; double e, f; long double g, h; }; int main(void) { struct Hfa value = {1.0f, 2.0f, 3.0f, 4.0f, 5.0, 6.0, 7.0L, 8.0L}; return (int)(value.a + value.h); }".into(),
        "struct S { int a; union { int b1; int b2; }; struct { int c; }; }; int main(void) { struct S s; s.a = 1; s.b1 = 2; s.c = 3; return s.a + s.b1 + s.c - 6; }".into(),
        "int main(void) { int a = 0; for (a = 0; a < 2; a++) { } return a; }".into(),
        "int main(void) { switch (1) { case 1: return 2; default: return 0; } }".into(),
        "struct Pair { int x; int y; }; int main(void) { struct Pair p = {1, 2}; return p.x; }".into(),
        "enum Color { RED, GREEN = 4, BLUE }; int main(void) { return GREEN; }".into(),
        "int main(void) { int a[3] = {1, 2, 3}; return a[0]; }".into(),
        "int main(void) { int a[3] = {[1] = 2}; return a[1]; }".into(),
        "int main(void) { int a = sizeof(int); return a; }".into(),
        "int main(void) { int a = (int)3.0; return a; }".into(),
        "int main(void) { char c = 'a'; return c; }".into(),
        "int main(void) { char *s = \"text\"; return s[0]; }".into(),
        "int main(void) { char *s = \"abc\" \"def\"; return s[0] + s[3]; }".into(),
        "int main(void) { unsigned long x = 0xffUL; return (int)x; }".into(),
        "int main(void) { double x = 1.25; return (int)x; }".into(),
        "int main(void) { int a = 0; { int b = 1; a = b; } return a; }".into(),
        "int identity(int x) { return x; }".into(),
        "int identity(int x) { return x; } int main(void) { int (*f)(int x) = identity; return f(1); }".into(),
        "static int counter; int main(void) { return counter; }".into(),
        "const int value = 3; int main(void) { return value; }".into(),
        "volatile int value; int main(void) { value = 1; return value; }".into(),
        "int main(void) { int a = 1, b = 2; return a + b; }".into(),
        "int main(void) { for (;;) { break; } return 0; }".into(),
        "typedef struct { int x; } Pair;".into(),
        "typedef enum { FIRST, SECOND = 4 } Choice;".into(),
        "struct Flex { int count; char data[]; };".into(),
        "struct Point { int x; int y; }; int main(void) { struct Point p = {.y = 2, .x = 1}; return p.x; }".into(),
        "int main(void) { unsigned int a = 0x2aU; unsigned long b = 077UL; long long c = 42LL; return (int)(a + b + c); }".into(),
        "int main(void) { double x = 1.0e+2; float y = .5f; return (int)(x + y); }".into(),
        "int main(void) { char c = '\\x41'; char *s = \"a\\tb\\n\"; return c + s[0]; }".into(),
        "#if defined(FLAG)\nint value = 1;\n#else\nint value = 2;\n#endif\n".into(),
        "#if !defined(WIN32) && (defined(_WIN32) || defined(_MSC_VER))\nint value;\n#endif\n".into(),
        "#ifdef FEATURE\nint value;\n#endif\n".into(),
        "#pragma GCC visibility push(default)\nint value;\n#pragma GCC visibility pop\n".into(),
        "#undef FEATURE\nint value;\n".into(),
    ];
    let mut parser = Parser::new(Language::c());
    for (index, source) in cases.iter_mut().enumerate() {
        assert!(
            clang_accepts(source),
            "clang rejected valid case {index}: {source}"
        );
        let tree = parser.parse(source).unwrap();
        assert!(
            !tree.root().has_error(),
            "parse rejected valid case {index}: {source}"
        );
        assert_tree(&tree);
    }
}

#[test]
fn generated_operators_and_exact_named_text() {
    for operator in [
        "+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>", "==", "!=", "<", "<=", ">", ">=", "&&",
        "||",
    ] {
        let source = format!("int f(int a, int b) {{ return a {operator} b; }}");
        assert!(clang_accepts(&source), "clang rejected {source}");
        let tree = Parser::new(Language::c()).parse(&source).unwrap();
        assert!(!tree.root().has_error(), "parser rejected {source}");
        assert_tree(&tree);
        let mut cursor = tree.root().walk();
        let mut binary = None;
        loop {
            let node = cursor.node();
            if [
                "relational_expression",
                "additive_expression",
                "multiplicative_expression",
                "logical_and_expression",
                "logical_or_expression",
                "bitwise_and_expression",
                "bitwise_or_expression",
                "bitwise_xor_expression",
                "shift_expression",
                "equality_expression",
            ]
            .contains(&node.kind())
                && std::str::from_utf8(node.text()).unwrap().contains(operator)
            {
                binary = Some(node);
                break;
            }
            if !cursor.step_preorder() {
                break;
            }
        }
        let binary = binary.expect("operator expression node");
        assert_eq!(
            std::str::from_utf8(binary.text()).unwrap(),
            format!("a {operator} b")
        );
    }
}

#[test]
fn precedence_and_chained_relations_keep_exact_named_spans() {
    let source = "int f(int a, int b, int c) { return a + b * c; }";
    let tree = Parser::new(Language::c()).parse(source).unwrap();
    assert!(!tree.root().has_error());
    assert_tree(&tree);
    for (kind, expected) in [
        ("additive_expression", "a + b * c"),
        ("multiplicative_expression", "b * c"),
    ] {
        let mut cursor = tree.root().walk();
        let node = loop {
            if cursor.node().kind() == kind
                && std::str::from_utf8(cursor.node().text()).unwrap() == expected
            {
                break cursor.node();
            }
            assert!(cursor.step_preorder(), "missing {kind}");
        };
        assert_eq!(std::str::from_utf8(node.text()).unwrap(), expected);
    }

    let source = "int f(int a, int b, int c) { return a < b && b < c; }";
    assert!(clang_accepts(source));
    let tree = Parser::new(Language::c()).parse(source).unwrap();
    assert!(
        !tree.root().has_error(),
        "relational operators were swallowed: {source}"
    );
    assert_tree(&tree);
    let mut cursor = tree.root().walk();
    let node = loop {
        if cursor.node().kind() == "logical_and_expression" {
            break cursor.node();
        }
        assert!(cursor.step_preorder(), "missing logical-and expression");
    };
    assert_eq!(std::str::from_utf8(node.text()).unwrap(), "a < b && b < c");
}

#[test]
fn comma_operator_keeps_its_exact_subtree_and_precedence() {
    let source = "int f(int a, int b) { a++, b++; return a; }";
    assert!(clang_accepts(source));
    let tree = Parser::new(Language::c()).parse(source).unwrap();
    assert!(!tree.root().has_error());
    assert_tree(&tree);

    let mut cursor = tree.root().walk();
    let node = loop {
        if cursor.node().kind() == "comma_expression" {
            break cursor.node();
        }
        assert!(cursor.step_preorder(), "missing comma expression");
    };
    assert_eq!(std::str::from_utf8(node.text()).unwrap(), "a++, b++");
}

#[test]
fn malformed_cases_are_rejected_by_clang_and_parser() {
    let cases = [
        "int main(void) { int x = ; }",
        "int main(void) { return 0 }",
        "int main(void) { if (1 { return 0; } }",
        "int main(void) { while (1 { } }",
        "int main(void) { for (;;) return 0 }",
        "int main(void) { break }",
        "int main(void) { continue }",
        "int main(void) { int a[2 = {0}; }",
        "int main(void) { int a = (1 + ); }",
        "int main(void) { return 1 2; }",
        "int main(void) { int x }",
        "int main(void) { return (int); }",
        "struct S { int x;",
        "enum E { A,, B };",
        "int f(int x,) { return x; }",
        "int f(const char **s,) { return **s; }",
        "int f(...,);",
        "int f(int count, ..., int value);",
        "int f(void context);",
        "int main(void) { switch (1) { case: return 0; } }",
        "int main(void) { do { } while (1) return 0; }",
        "int main(void) { int *p = ; }",
        "int main(void) { char c = ''; }",
        "int main(void) { return sizeof(); }",
        "int f(void) { return _Generic(1, int:); }",
        "int f(void) { return _Generic(1, int 2); }",
        "int main(void) { int x = 0; x += ; }",
        "int main(void) { return 1 ? 2; }",
        "int main(void) { int x = 0; @; return x; }",
        "int main(void) { return 'unterminated; }",
        "int main(void) { int x = 0; return x }",
        "int main(void) { int x = 0 return x; }",
        "int main(void) { int x = 09; return x; }",
        "int main(void) { unsigned x = 1UU; return (int)x; }",
        "int main(void) { int x = 0x; return x; }",
        "int main(void) { char c = '\\x'; return c; }",
        "int main(void) { char *s = \"\\x\"; return 0; }",
        "int main(void) { int a = 0; return a,; }",
        "#define",
        "signed unsigned int value;",
        "long short value;",
        "int f(signed unsigned char x);",
        "int f(const void context);",
        "int f(void) { return (unknown_type){,}; }",
        "int f(void) { return ({ int x = ; x; }); }",
        "typedef int (*fptr)(,);",
        "int value = 0B102;",
        "int value = 0b;",
        "int value = 0X;",
        "int value = 1''2;",
        "double value = 0x1p;",
        "enum E: int { A,, B };",
        "enum E: { A };",
        "int f(void) { __try {} __except () {} }",
        "int f(void) { __try {} __finally }",
        "int f(void) { __leave }",
        "int f(void) { __asm__(\"nop\" : [value] \"=r\"()); }",
        "int f(void) { __asm__(\"nop\" : : : : :); }",
        "int f(void) { __asm__(\"nop\" : \"=r\"(value),); }",
        "int value __attribute__((aligned(4));",
        "[[gnu: :hot]] int value;",
        "[[nodiscard] int value;",
        "struct __declspec() S {};",
        "int value [[deprecated(]];",
    ];
    for (index, source) in cases.iter().enumerate() {
        assert!(
            !clang_accepts(source),
            "clang accepted malformed case {index}: {source}"
        );
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "parser accepted malformed case {index}: {source}"
        );
        assert_tree(&tree);
    }
}

#[test]
fn incremental_reparse_matches_fresh_node_array() {
    let source = "int value = 10; int main(void) { return value; }";
    let changed = "int value = 100; int main(void) { return value; }";
    let mut parser = Parser::new(Language::c());
    let _old = parser.parse(source).unwrap();
    let incremental = parser
        .reparse(
            changed,
            Edit {
                start_byte: 12,
                old_end_byte: 14,
                new_end_byte: 15,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::c()).parse(changed).unwrap();
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert_tree(&incremental);
    assert_tree(&fresh);
}

#[test]
fn final_preprocessor_directive_reparses_when_newline_is_added() {
    let source = "#pragma GCC visibility push(default)";
    let changed = "#pragma GCC visibility push(default)\nint value;\n";
    assert!(clang_accepts(source));
    assert!(clang_accepts(changed));

    let mut parser = Parser::new(Language::c());
    let initial = parser.parse(source).unwrap();
    assert!(!initial.root().has_error());
    assert_tree(&initial);

    let incremental = parser
        .reparse(
            changed,
            Edit {
                start_byte: source.len() as u32,
                old_end_byte: source.len() as u32,
                new_end_byte: changed.len() as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::c()).parse(changed).unwrap();
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert!(!incremental.root().has_error());
    assert_tree(&incremental);
    assert_tree(&fresh);
}

#[test]
fn ordinary_c_forms_keep_named_subtrees_and_reparse() {
    let source = concat!(
        "#define NO_MAIN\n",
        "signed char d; signed long int l;\n",
        "typedef int (*fptr)(int);\n",
        "typedef unsigned long size_t; size_t count;\n",
        "typedef unsigned char uint8_t; uint8_t byte;\n",
        "enum efoo; union ufoo;\n",
        "char *joined = \"text\" \"suffix\";\n",
        "struct S { int value; int (*fmember)(enum efoo x); };\n",
        "int parameters(signed char c, signed long int n, const void *context) { return c + (int)n + (context != 0); }\n",
        "#if 0\n#error\n#endif\n#if 0\n#error fail message\n#endif\n#if 0\n#error \"ignored message\"\n#endif\n",
        "int compound(void) { return ((struct S){1, 0}).value + ((int){2}) + ((int[2]){3, 4})[0]; }\n",
        "int statement_expression(void) { return ({ int i = 1; while (i < 2) i++; i; }); }\n",
    );
    assert!(clang_accepts(source));
    let tree = Parser::new(Language::c()).parse(source).unwrap();
    assert!(!tree.root().has_error());
    assert_tree(&tree);
    assert_named_text(&tree, "preproc_def", "#define NO_MAIN");
    assert_named_text(&tree, "primitive_type", "signed char");
    assert_named_text(&tree, "primitive_type", "signed long int");
    assert_named_text(&tree, "parameter_declaration", "signed char c");
    assert_named_text(&tree, "parameter_declaration", "signed long int n");
    assert_named_text(&tree, "parameter_declaration", "const void *context");
    assert_named_text(&tree, "type_definition", "typedef int (*fptr)(int);");
    assert_named_text(&tree, "type_definition", "typedef unsigned long size_t;");
    assert_named_text(&tree, "type_definition", "typedef unsigned char uint8_t;");
    assert_named_text(&tree, "string_literal", "\"text\" \"suffix\"");
    assert_named_text(&tree, "enum_specifier", "enum efoo;");
    assert_named_text(&tree, "preproc_error", "#error");
    assert_named_text(&tree, "preproc_error", "#error fail message");
    assert_named_text(&tree, "preprocessor_error_item", "fail");
    assert_named_text(&tree, "preprocessor_error_item", "message");
    assert_named_text(&tree, "preprocessor_error_item", "\"ignored message\"");
    assert_named_text(&tree, "declaration", "union ufoo;");
    assert_named_text(
        &tree,
        "function_pointer_declarator",
        "(*fmember)(enum efoo x)",
    );
    assert_named_text(&tree, "compound_literal", "(struct S){1, 0}");
    assert_named_text(&tree, "compound_literal", "(int){2}");
    assert_named_text(&tree, "compound_literal", "(int[2]){3, 4}");
    assert_named_text(
        &tree,
        "gnu_statement_expression",
        "({ int i = 1; while (i < 2) i++; i; })",
    );

    let changed = source.replace("(struct S){1, 0}", "(struct S){2, 0}");
    let edit_start = source.find("(struct S){1, 0}").unwrap() + "(struct S){".len();
    let mut parser = Parser::new(Language::c());
    let _old = parser.parse(source).unwrap();
    let incremental = parser
        .reparse(
            &changed,
            Edit {
                start_byte: edit_start as u32,
                old_end_byte: edit_start as u32 + 1,
                new_end_byte: edit_start as u32 + 1,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::c()).parse(&changed).unwrap();
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert_tree(&incremental);
    assert_tree(&fresh);
    assert_named_text(&incremental, "compound_literal", "(struct S){2, 0}");
}

#[test]
fn structured_attributes_keep_full_source_and_real_arguments() {
    for (source, kind, text, old, new) in [
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/3b1210962dee58eba8f17f01170efa2f1e58fc778717784689b978288fd56609.c"
            ),
            "attribute",
            "__aligned__(__alignof__(long long))",
            "__clang_max_align_nonce1",
            "first_nonce",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/55417cee4e5b2e4c07eff5a24007d84c077221d7d7aa79d44f571291b180b679.c"
            ),
            "unresolved_attribute",
            "SOME_ATTR(1)",
            "return 5",
            "return 6",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/78fe5234ca4893e1ddfa82f94cf346ffd92908626bf1855dacc339f65de26ea8.c"
            ),
            "attribute",
            "__nothrow__",
            "alignas(16)",
            "alignas(32)",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/e4dfb210188d6a99e3212a978d356bb797326bb7e1f9de140874612cf20eb6c0.c"
            ),
            "ms_declspec_modifier",
            "__declspec(dllexport)",
            "s2",
            "s3",
        ),
        (
            "[[gnu::const, nodiscard]] int f(void); int value [[maybe_unused]]; typedef int T [[deprecated]];",
            "attribute",
            "gnu::const",
            "maybe_unused",
            "deprecated",
        ),
        (
            "void f[[gnu::always_inline]]();",
            "attribute_declaration",
            "[[gnu::always_inline]]",
            "always_inline",
            "hot",
        ),
        (
            "extern __attribute__((visibility(\"hidden\"))) int f(void) __attribute__((const, noreturn));",
            "attribute_name",
            "noreturn",
            "hidden",
            "default",
        ),
        (
            "struct __attribute__((__packed__)) S { int field __attribute__((aligned(4))); } __attribute__((aligned(16)));",
            "attribute",
            "aligned(4)",
            "aligned(4)",
            "aligned(8)",
        ),
        (
            "enum E { A } __attribute__((aligned(16)));",
            "attribute",
            "aligned(16)",
            "aligned(16)",
            "aligned(8)",
        ),
        (
            "[ [maybe_unused] ] int value;",
            "attribute_declaration",
            "[ [maybe_unused] ]",
            "value",
            "next",
        ),
        (
            "#define ATTR [[gnu::hot]]\n#define GNU_ATTR __attribute__((const))\n#define DECLSPEC __declspec(noinline)\nint value;\n",
            "preproc_def",
            "#define ATTR [[gnu::hot]]",
            "int value",
            "int next",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
}

#[test]
fn gnu_assembly_and_terminal_labels_keep_full_trees() {
    for (source, kind, text, old, new) in [
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/0575a3dad92031522896520f5a8cbae93b070146baf7f272ad3dd3b2a0bf0530.c"
            ),
            "gnu_asm_operand",
            "[y] \"=r\" ((uintptr_t) y)",
            "\"r2\"",
            "\"r3\"",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/7a1af0f37122b2980077acab6f5e34828769e1d13a05102479faae63ba38741d.c"
            ),
            "string_literal",
            "\"x\" \"10\"",
            "\"10\"",
            "\"11\"",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/eb9c8df0e36bb1e6b1b54b9e98e15d87b5a3ca22116a23b76d7f24e6b86806fe.c"
            ),
            "gnu_asm_operand",
            "\"+m\"(rp[0])",
            "rp[0]",
            "rp[1]",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/1e4e667cba538100bce2a0f8186c407919c4b9267b07e1f3242feb20d748a662.c"
            ),
            "attribute_name",
            "__nothrow__",
            "__xpg_strerror_r",
            "__xpg_strerror_s",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/88ac5f168ef681ee06f605d2415cd510753c0feaa42b962a46466aae52c845f0.c"
            ),
            "terminal_case_label",
            "default:",
            "[[likely]]",
            "[[unlikely]]",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    for (qualifier, sections) in [
        ("", "::"),
        (" volatile", "::: \"memory\""),
        ("", ": \"=r\"(value) :: \"memory\""),
        (" goto", ": : :: end"),
        (" goto", "::::end"),
        (" goto", ": \"=r\"(value) : : \"memory\" : end"),
    ] {
        let source =
            format!("void f(void) {{ int value = 0; __asm__{qualifier}(\"\" {sections}); end:; }}");
        assert!(clang_accepts(&source), "{source}");
        assert_complete_edit(&source, &[], "value = 0", "value = 1");
    }
}

#[test]
fn attribute_scopes_match_clang_before_declarators_complete() {
    for source in [
        "typedef char T; int f(int T) __attribute__((aligned(sizeof(T)))); T value;",
        "typedef char T; int f(void) { int T __attribute__((aligned(sizeof(T)))) = 0; return sizeof(T); }",
    ] {
        let native = clang_output(source, true);
        assert!(
            native.status.success(),
            "{}",
            String::from_utf8_lossy(&native.stderr)
        );
        let ast = String::from_utf8(native.stdout).unwrap();
        assert_eq!(
            ast.lines()
                .filter(|line| line.contains("UnaryExprOrTypeTraitExpr")
                    && line.contains("sizeof 'T':'char'"))
                .count(),
            1
        );
        assert_complete_edit(
            source,
            &[("type_descriptor", "T")],
            "aligned(sizeof(T))",
            "aligned(2 * sizeof(T))",
        );
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        let mut cursor = tree.root().walk();
        let mut descriptors = 0;
        loop {
            let node = cursor.node();
            descriptors += usize::from(node.kind() == "type_descriptor" && node.text() == b"T");
            if !cursor.step_preorder() {
                break;
            }
        }
        assert_eq!(descriptors, 1, "{}", tree.sexp());
    }
}

#[test]
fn typed_enums_ms_handlers_and_unresolved_typedefs_keep_full_trees() {
    for (source, kind, text, old, new) in [
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/025118089b23645b7e08128d813d332d440cd7f31ef0c4001e766f4700c1112e.c"
            ),
            "preproc_conditional",
            "#ifdef A",
            "val2 = 'hey'",
            "val2 = 'new'",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/245bbccdb5203a63729759134e3600ba448e24c08de0c5c183e965910ccaee5f.c"
            ),
            "ms_leave_statement",
            "__leave;",
            "arg = 3",
            "arg = 4",
        ),
        (
            include_str!(
                "../../../artifacts/parity-corpus-inputs/c/4afc913a63c396362f01ee07e86e41287e25bc92351ea7aae64cc2b40e46b515.c"
            ),
            "unresolved_type_definition",
            "typedef signed signed unsigned;",
            "greg_t",
            "greg_next_t",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    let source = concat!(
        include_str!(
            "../../../artifacts/parity-corpus-inputs/c/4afc913a63c396362f01ee07e86e41287e25bc92351ea7aae64cc2b40e46b515.c"
        ),
        "\null value;\n"
    );
    let language = Language::c();
    let tree = Parser::new(language).parse(source).unwrap();
    assert_eq!(tree.statistics().errors, 0);
    assert_tree(&tree);
    assert_named_text(&tree, "type_name", "ull");
    assert_eq!(
        tree.nodes()
            .iter()
            .filter(|node| language.symbol_name(node.symbol) == Some("unresolved_type_definition"))
            .count(),
        6
    );
    let legal = "typedef unsigned long int long ull; ull value;";
    assert!(clang_accepts(legal));
    assert_complete_edit(legal, &[("type_name", "ull")], "value", "next");
    for words in [
        "unsigned long int",
        "long long",
        "short short",
        "unsigned unsigned short",
        "signed signed short",
        "signed signed unsigned",
    ] {
        let source = format!("typedef {words};");
        let tree = Parser::new(language).parse(&source).unwrap();
        assert_eq!(tree.statistics().errors, 0);
        assert!(!tree.sexp().contains("typedef_declarator_name"));
        assert_tree(&tree);
    }
}

#[test]
fn unicode_identifiers_keep_exact_bytes_names_and_scopes() {
    for source in ["int \u{1f4a5};", "int \u{0301}name;", "int \u{0661}name;"] {
        assert!(
            !clang_output_with_args(source, false, &["-std=c2x", "-pedantic-errors"])
                .status
                .success(),
            "{source}"
        );
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
    assert_complete_edit(
        include_str!(
            "../../../artifacts/parity-corpus-inputs/c/e211c1da42ff851caf9c3a9cb7df087ea9f5e1450da603fda6b9e6ce195c4fb5.c"
        ),
        &[
            ("identifier", "\u{00b5}s"),
            ("identifier", "blah_accent\u{00e9}"),
        ],
        "blah_accent\u{00e9}",
        "blah_accent\u{6f22}",
    );
    assert_complete_edit(
        include_str!(
            "../../../artifacts/parity-corpus-inputs/c/f73589798d81d80b28e52baff4f99662798e5de70506f79f3af3c08085b70692.c"
        ),
        &[("identifier", "$f")],
        "$f",
        "$flag",
    );
    for source in [
        "typedef int \u{0394}; \u{0394} value; int f(\u{0394} \u{03c0}) { return (\u{0394})\u{03c0}; }",
        "typedef int \u{0394}; int f(int \u{0394}, int value) { return (\u{0394})*value; } \u{0394} result;",
        "#define \u{0394}(x) x\nint f(void) { return \u{0394}(1); }\n",
        "int e\u{0301}; int \u{10400};",
    ] {
        assert!(clang_accepts(source), "{source}");
        assert_complete_edit(source, &[], "int", "long");
    }
}

#[test]
fn numeric_forms_keep_values_unresolved_when_required() {
    assert_complete_edit(
        include_str!(
            "../../../artifacts/parity-corpus-inputs/c/f583b2da87da7861b3bf4c72f0ad8ef1665f5bd6fa59ff71c5a6ee2f7ef72cb8.c"
        ),
        &[
            ("unresolved_number", "0.1E"),
            ("number", "1'000'000.000'001"),
            ("number", "0B1"),
        ],
        "0.1E,",
        "0.1E2,",
    );
    for literal in [
        "0XAC00",
        "0B101",
        "1'000'000.000'001",
        "0x10.1p0",
        "2.0dd",
        "5wb",
        "42uWB",
        ".1E4f",
        "58.",
    ] {
        let source = format!("double value = {literal};");
        assert_complete_edit(&source, &[("number", literal)], "value", "next");
    }
}

#[test]
fn declaration_modifiers_and_primitive_orders_keep_complete_trees() {
    for (source, kind, text, old, new) in [
        (
            "unsigned const char *c;",
            "primitive_type",
            "unsigned const char",
            "c;",
            "next;",
        ),
        (
            "void foo() {\n  int *_Nonnull n;\n}\n",
            "type_qualifier",
            "_Nonnull",
            "n;",
            "next;",
        ),
        (
            "int static inline do_stuff(int arg1) {\n  return 5;\n}\n",
            "storage_class_specifier",
            "static inline",
            "return 5",
            "return 6",
        ),
        (
            "struct s2\n{\n    int * __restrict x;\n    int * __sptr psp;\n    int * __uptr pup;\n    int * __unaligned pup;\n};\n\nvoid sum2(int n, int * __restrict a, int * __restrict b,\n          int * c, int * d) {\n   int i;\n   for (i = 0; i < n; i++) {\n      a[i] = b[i] + c[i];\n      c[i] = b[i] + d[i];\n    }\n}\n\nvoid MyFunction(char * __uptr myValue);\n",
            "ms_pointer_modifier",
            "__sptr",
            "__sptr",
            "__uptr",
        ),
        (
            "void fn (int *__restrict__ rptr) {\n  int *ptr = rptr;\n  *ptr = 0;\n}\n",
            "type_qualifier",
            "__restrict__",
            "*ptr = 0",
            "*ptr = 1",
        ),
        (
            "unsigned short int a;\nlong int b, c = 5, d;\nfloat d, e;\nunsigned f;\nshort g, h;\nint unsigned short i;\nunsigned int long j;\n",
            "primitive_type",
            "int unsigned short",
            "unsigned int long j",
            "unsigned long int j",
        ),
        (
            "_Noreturn void kill(void) {\n  printf(\"Killing the program\\n\");\n  exit(0);\n}\n",
            "type_qualifier",
            "_Noreturn",
            "exit(0)",
            "exit(1)",
        ),
        (
            "const _Atomic unsigned long int x = 5; constexpr int y = 8; __thread int z = 9; alignas(16) int i; _Alignas(int) int j; noreturn void stop() {}",
            "alignas_qualifier",
            "_Alignas(int)",
            "alignas(16)",
            "alignas(32)",
        ),
        (
            "_Atomic(int) value;",
            "atomic_type_specifier",
            "_Atomic(int)",
            "value;",
            "next;",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    for specifier in [
        "char unsigned",
        "int signed short",
        "long unsigned int long",
        "double long",
    ] {
        let source = format!("{specifier} value;");
        assert!(clang_accepts(&source), "{source}");
        assert_complete_edit(&source, &[("primitive_type", specifier)], "value", "next");
    }
    for source in [
        "signed unsigned int value;",
        "long short value;",
        "int f(signed unsigned char x);",
        "unsigned const float value;",
        "_Atomic() value;",
        "_Alignas() int value;",
    ] {
        assert!(!clang_accepts(source), "{source}");
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn macro_arguments_extensions_and_linkage_keep_complete_trees() {
    for (source, kind, text, old, new) in [
        (
            "int main(int argc, const char **argv);\nstatic foo bar();\nstatic baz quux(...);\n",
            "variadic_parameter_items",
            "...",
            "quux",
            "quux_next",
        ),
        (
            "#define TAKES_BLOCK(x, block) for (i = 0; i < x; i++) block\n\nint main(void) {\n  {\n    int x = 0;\n  }\n  TAKES_BLOCK(10, {\n    // Doesn't matter what I put in here\n  });\n}\n",
            "compound_statement",
            "{\n    // Doesn't matter what I put in here\n  }",
            "TAKES_BLOCK(10",
            "TAKES_BLOCK(11",
        ),
        (
            "int main() {\n  x = (SomeType) {\n    .f1.f2[f3] = 5,\n    .f4 = {},\n    .f5[1 ... 10] = -1,\n    f6: 6,\n  };\n  y = (struct SomeStruct) {\n    7,\n    8\n  };\n  z = (char const []) {'a', 'b'};\n}\n",
            "initializer_item",
            "f6: 6",
            "f6: 6",
            "f6: 7",
        ),
        (
            "int main() {\n  int a = 1;\n  b(a);\n  A(A *);\n}\n",
            "macro_type_argument",
            "A *",
            "b(a)",
            "b(a + 1)",
        ),
        (
            "int main() {\n  offsetof( struct x, a );\n  offsetof( x, a );\n  offsetof( x, a ) + 1;\n}\n",
            "macro_type_argument",
            "struct x",
            "a ) + 1",
            "a ) + 2",
        ),
        (
            "DEFINE_SOMETHING(THING_A, \"this is a thing a\");\nDEFINE_SOMETHING(THING_B, \"this is a thing b\", \"thanks\");\n",
            "unresolved_macro_invocation",
            "DEFINE_SOMETHING(THING_A, \"this is a thing a\");",
            "a thing a",
            "a thing next",
        ),
        (
            "int main() {\n  printf(\"hi! %d\\n\", x);\n  __assert_fail(\"some_error_message\", 115, __extension__ __func__);\n}\n",
            "extension_expression",
            "__extension__ __func__",
            "115",
            "116",
        ),
        (
            "extern \"C\" int foo();\n\nextern \"C\" int foo() { return 0; }\n\nextern \"C\" {\n  int bar();\n  int baz();\n}\n",
            "linkage_specification",
            "extern \"C\" {\n  int bar();\n  int baz();\n}",
            "return 0",
            "return 1",
        ),
        (
            "foo(\"hello\" PRI \" world\");\nfoo(\"hello\" PRI);\nfoo(\"hello\" \" world\");\nfoo(\"hello\" \" world \" PRI);\nfoo(PRI \"hello\" PRI);\nfoo(PRI \"hello\");\n",
            "string_literal",
            "\"hello\" PRI \" world\"",
            " world",
            " other",
        ),
        (
            "int take(int value); int f(void) { return take(other(value)); }",
            "call_expression",
            "other(value)",
            "other(value)",
            "other(value + 1)",
        ),
        (
            "extern \"C\" { typedef int T; } T value;",
            "type_specifier",
            "T",
            "T value",
            "T next_value",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    assert!(!clang_accepts("int f(...);"));
    for source in [
        "DECL(int;",
        "void f(void) { F({ int x = ; }); }",
        "extern \"C\" { int f(,); }",
        "int f(...,);",
        "int f(void) { return __extension__ ; }",
    ] {
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn old_style_function_definitions_keep_names_scopes_and_full_bodies() {
    let source = include_str!("../../../dataset/c/upstream/libevent/strlcpy.c");
    assert_eq!(source.len(), 2582);
    assert_complete_edit(
        source,
        &[
            (
                "old_style_function_header",
                "size_t\nevent_strlcpy_(dst, src, siz)",
            ),
            ("old_style_parameter", "dst"),
            ("return_statement", "return (s - src - 1);"),
        ],
        "event_strlcpy_",
        "event_strlcpy_length_",
    );
    for (source, parameters) in [
        (
            "int foo(bar, baz, qux) int bar, baz; char *qux; { return bar+baz+qux[0]; }",
            "(bar, baz, qux)",
        ),
        (
            "typedef int T; int foo(value) int value; { int x=2; value * x; return value; } T output;",
            "(value)",
        ),
    ] {
        assert!(clang_accepts(source), "{source}");
        assert_complete_edit(
            source,
            &[("old_style_parameter_list", parameters)],
            "foo",
            "updated",
        );
    }
    for source in [
        "int f(a,) int a; { return a; }",
        "int f(a) int a = ; { return a; }",
        "typedef int T; int f(T) int T; { return T; }",
    ] {
        assert!(!clang_accepts(source), "{source}");
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn abstract_function_pointers_and_call_modifiers_keep_complete_trees() {
    for (source, bytes, kind, text, old, new) in [
        (
            include_str!("../../../dataset/c/upstream/libevent/evutil_rand.c"),
            5341,
            "abstract_function_pointer_declarator",
            "(*)(void*,size_t)",
            "(*)(void*,size_t)",
            "(*)(void*,unsigned long)",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/signal.c"),
            12535,
            "ordinary_function_pointer_declarator",
            "(__cdecl *handler)(int)",
            "__cdecl *handler",
            "__stdcall *handler",
        ),
    ] {
        assert_eq!(source.len(), bytes);
        assert_complete_edit(source, &[(kind, text)], old, new);
    }

    for (source, kind, text) in [
        (
            "__cdecl void mymethod(){ return; } __fastcall void other(){ return; }",
            "ms_call_modifier",
            "__cdecl",
        ),
        (
            "void (__stdcall g)() { } void __stdcall h(); void (__stdcall j());",
            "parenthesized_function_declarator",
            "(__stdcall j())",
        ),
        (
            "typedef void(__stdcall *fp)(); fp callback;",
            "type_definition",
            "typedef void(__stdcall *fp)();",
        ),
        (
            "typedef int T; void (__stdcall g)(int T) { int value=1; T * value; } T x;",
            "multiplicative_expression",
            "T * value",
        ),
        (
            "typedef int T; __cdecl void g(int T) { int value=1; T * value; } T x;",
            "declaration",
            "T x;",
        ),
    ] {
        let (old, new) = if source.contains("__cdecl") {
            ("__cdecl", "__stdcall")
        } else {
            ("__stdcall", "__cdecl")
        };
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
    assert_complete_edit(
        "typedef void callback(void *, unsigned long); callback *pointer;",
        &[(
            "type_definition",
            "typedef void callback(void *, unsigned long);",
        )],
        "unsigned long",
        "unsigned int",
    );

    for source in [
        "int f(void) { return (void (*)(,))pointer; }",
        "void (__stdcall *handler)(,);",
        "void __cdecl f( {}",
    ] {
        assert!(!clang_accepts(source), "{source}");
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn macro_types_qualifiers_and_inline_structs_keep_complete_source_trees() {
    for (source, bytes, kind, text, old, new) in [
        (
            include_str!("../../../dataset/c/upstream/cjson/cJSON_Utils.c"),
            40997,
            "macro_type_specifier",
            "CJSON_PUBLIC(char *)",
            "CJSON_PUBLIC(char *)",
            "CJSON_PUBLIC(unsigned char *)",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/epolltable-internal.h"),
            41360,
            "inline_struct_specifier",
            "struct operation {\n\tint events;\n\tint op;\n}",
            "epoll_op_table[]",
            "epoll_operations[]",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/sample/https-client.c"),
            13591,
            "type_descriptor",
            "unsigned char const **",
            "(unsigned char const **)",
            "(unsigned char const *)",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/libevent/sample/openssl_hostname_validation.c"
            ),
            7101,
            "macro_type_specifier",
            "STACK_OF(GENERAL_NAME)",
            "STACK_OF(GENERAL_NAME)",
            "STACK_OF(ALTERNATE_NAME)",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test-export/test-export.c"),
            2170,
            "parameter_type_specifier",
            "char const",
            "char const *argv[]",
            "char const *args[]",
        ),
    ] {
        assert_eq!(source.len(), bytes);
        assert_complete_edit(source, &[(kind, text)], old, new);
    }

    for (source, kind, text) in [
        (
            "typedef const struct { int member; } *ptr; ptr value;",
            "inline_struct_specifier",
            "struct { int member; }",
        ),
        (
            "char const * volatile restrict pointer;",
            "type_qualifier_list",
            "volatile restrict",
        ),
        (
            "int f(char const *p, int * volatile restrict q) { return *q + p[0]; }",
            "parameter_type_specifier",
            "char const",
        ),
        (
            "typedef struct Named { int value; } Named; Named const *p;",
            "type_specifier",
            "Named const",
        ),
    ] {
        assert!(clang_accepts(source), "{source}");
        assert_complete_edit(source, &[(kind, text)], "const", "volatile");
    }
    assert_complete_edit(
        "Unknown const *p;",
        &[("unresolved_type_specifier", "Unknown")],
        "*p",
        "*q",
    );
    assert_complete_edit(
        "GIT_INLINE(int *) x = 5;",
        &[("macro_type_specifier", "GIT_INLINE(int *)")],
        "5",
        "6",
    );

    for source in [
        "WRAP(int) value = ;",
        "static const struct S { int = 3; } value;",
        "int f(char const *p, int * volatile restrict) { return ; +; }",
    ] {
        assert!(!clang_accepts(source), "{source}");
        let tree = Parser::new(Language::c()).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}");
        assert_tree(&tree);
    }
}

#[test]
fn callbacks_sizeof_and_string_macros_keep_complete_source_trees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for (source, bytes, kind, text, old, new) in [
        (
            include_str!("../../../dataset/c/upstream/libevent/minheap-internal.h"),
            7042,
            "sizeof_expression",
            "sizeof *p",
            "sizeof *p",
            "sizeof(*p)",
        ),
        (
            include_str!("../../../dataset/c/upstream/libevent/test/tinytest.h"),
            4450,
            "function_pointer_declarator",
            "(*setup_fn)(const struct testcase_t *)",
            "setup_fn",
            "setup_callback",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/extras/fixture/src/unity_fixture.h"
            ),
            3348,
            "ordinary_function_pointer_declarator",
            "(*runAllTests)(void)",
            "runAllTests",
            "runSelectedTests",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/extras/fixture/test/unity_output_Spy.c"
            ),
            1206,
            "string_literal",
            "\"Internal malloc failed in Spy Create():\" __FILE__",
            "Spy Create():",
            "Spy Allocation():",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/examples/example_2/test/test_runners/TestProductionCode2_Runner.c"
            ),
            271,
            "parenthesized_function_header",
            "TEST_GROUP_RUNNER(ProductionCode2)",
            "RUN_TEST_CASE",
            "RUN_TEST_CASE_AGAIN",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/examples/example_2/test/test_runners/TestProductionCode_Runner.c"
            ),
            700,
            "parenthesized_function_header",
            "TEST_GROUP_RUNNER(ProductionCode)",
            "RUN_TEST_CASE",
            "RUN_TEST_CASE_AGAIN",
        ),
        (
            include_str!(
                "../../../dataset/c/upstream/cjson/tests/unity/extras/fixture/test/unity_fixture_TestRunner.c"
            ),
            2593,
            "parenthesized_function_header",
            "TEST_GROUP_RUNNER(UnityFixture)",
            "RUN_TEST_CASE",
            "RUN_TEST_CASE_AGAIN",
        ),
    ] {
        assert_eq!(source.len(), bytes);
        assert_complete_edit(source, &[(kind, text)], old, new);
    }

    for (source, kind, text) in [
        (
            "int f(void) { return sizeof value.member + sizeof *pointer; }",
            "sizeof_expression",
            "sizeof value.member",
        ),
        (
            "int f(void) { return sizeof(char * ()); }",
            "type_descriptor",
            "char * ()",
        ),
        (
            "int f(void) { return sizeof(int) + value; }",
            "additive_expression",
            "sizeof(int) + value",
        ),
        (
            "int f(void) { return (const SomeType *)thing; }",
            "type_descriptor",
            "const SomeType *",
        ),
        (
            "int f(void) { char *s = PREFIX \"text\" SUFFIX; return s[0]; }",
            "string_literal",
            "PREFIX \"text\" SUFFIX",
        ),
        (
            "int f(void) { char buffer[*]; return sizeof buffer; }",
            "optional_array_declarator",
            "[*]",
        ),
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
        assert_named_text(&tree, kind, text);
        let loaded = Parser::new(image.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), loaded.nodes());
    }

    for source in [
        "int f(void) { return sizeof *; }",
        "struct S { void *(*callback)(,); };",
        "void f(void (*callback)(,));",
        "MACRO(Name { }",
        "int f(void) { char *s = \"text\" + ; }",
        "int f(void) { return \"text\" 1; }",
    ] {
        assert!(!clang_accepts(source), "{source}");
        let tree = Parser::new(language).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn extended_directives_and_continued_comments_keep_complete_trees() {
    let language = Language::c();
    let image = PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
    for (source, kind, text, old, new) in [
        (
            "\n// hello \\\n   this is still a comment\nthis_is_not a_comment;\n\n",
            "declarator_name",
            "a_comment",
            "a_comment",
            "a_value",
        ),
        (
            "\nint a = 3; // Hello \\\\\nWorld\n\n",
            "declarator_name",
            "a",
            "3",
            "4",
        ),
        (
            "\n#ifndef DEFINE1\nint j;\n#elifndef DEFINE2\nint k;\n#endif\n\n#ifdef DEFINE2\nssize_t b;\n#elifdef DEFINE3\nssize_t c;\n#else\nint b;\n#endif\n\n",
            "preproc_conditional",
            "#elifdef DEFINE3",
            "DEFINE3",
            "DEFINE4",
        ),
        (
            "\n#include \"some/path.h\"\n#include <stdint.h>\n#include MACRO\n#include MACRO(arg1, arg2)\n\n",
            "preproc_include",
            "#include MACRO(arg1, arg2)",
            "arg2",
            "arg3",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }

    for source in [
        "\n// one \\\n   two\n\n",
        "\n// one \\a \\b \\\n   two\n// one \\c \\d\n",
        "// one \\\r\n two\r\nint value;\r\n",
        "\n;\n\n",
        "int f(void) { return u8'\\x1A'; }",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_eq!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
        let loaded = Parser::new(image.language()).parse(source).unwrap();
        assert_eq!(tree.nodes(), loaded.nodes());
    }
    for source in [
        "#elifdef\n",
        "#elifndef\n",
        "#include\n",
        "#include MACRO(\n",
        "#include MACRO(arg1,, arg2)\n",
        "int f(void) { return u8''; }",
    ] {
        let tree = Parser::new(language).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn inline_enum_definitions_keep_complete_trees_and_reparse() {
    let source = include_str!("../../../dataset/c/examples/log-query/src/csv.c");
    assert_eq!(source.len(), 4710);
    let language = Language::c();
    for (source, kind, text, old, new) in [
        (
            source,
            "enum_field_specifier",
            "enum { FIELD_START, UNQUOTED, QUOTED, AFTER_QUOTE }",
            "reader->line = 1U",
            "reader->line = 2U",
        ),
        (
            "enum State { READY, DONE } state = READY;",
            "enum_field_specifier",
            "enum State { READY, DONE }",
            "state = READY",
            "state = DONE",
        ),
        (
            "enum { READY, DONE, } state = READY;",
            "enum_field_specifier",
            "enum { READY, DONE, }",
            "state = READY",
            "state = DONE",
        ),
        (
            "typedef enum State { READY, DONE, } State; State state = READY;",
            "type_definition",
            "typedef enum State { READY, DONE, } State;",
            "state = READY",
            "state = DONE",
        ),
        (
            "typedef enum { READY, DONE, } State; State state = READY;",
            "type_definition",
            "typedef enum { READY, DONE, } State;",
            "state = READY",
            "state = DONE",
        ),
    ] {
        if source.len() != 4710 {
            assert!(clang_accepts(source), "{source}");
        }
        assert_complete_edit(
            source,
            &[(kind, text), ("declarator_name", "state")],
            old,
            new,
        );
    }

    for source in [
        "enum { READY,, DONE } state;",
        "enum State { READY } state = ;",
        "enum { READY } state",
        "enum { READY state;",
        "typedef enum { READY,, } State;",
    ] {
        assert!(!clang_accepts(source), "{source}");
        let tree = Parser::new(language).parse(source).unwrap();
        assert_ne!(tree.statistics().errors, 0, "{source}: {}", tree.sexp());
        assert_tree(&tree);
    }
}

#[test]
fn c_extended_declarations_conditionals_and_for_declarators_parse_and_reparse() {
    for (source, kind, text, old, new) in [
        (
            "int reverse_sum(int *arr, long n) {\n    long acc = 0;\n    for (long i = 0, j = n - 1; i < j; i++, j--) {\n        acc += arr[i] + arr[j];\n    }\n    return (int)acc;\n}\n",
            "for_statement",
            "for (long i = 0, j = n - 1; i < j; i++, j--) {\n        acc += arr[i] + arr[j];\n    }",
            "n - 1",
            "n - 2",
        ),
        (
            "const char *banner(void) {\n    return \"prefix \"\n#if defined(EXTRA_MSG)\n        \"middle \"\n#endif\n        \"suffix\";\n}\n",
            "return_statement",
            "return \"prefix \"\n#if defined(EXTRA_MSG)\n        \"middle \"\n#endif\n        \"suffix\";",
            "EXTRA_MSG",
            "ALT_MSG",
        ),
        (
            "const char *limit_msg(void) {\n    return \"must be under \" STRINGIFY(MAX_LEN) \" bytes\";\n}\n",
            "string_literal",
            "\"must be under \" STRINGIFY(MAX_LEN) \" bytes\"",
            "MAX_LEN",
            "MIN_LEN",
        ),
        (
            "static __attribute__((always_inline)) inline int fast_add(int a, int b) {\n    return a + b;\n}\n",
            "function_definition",
            "static __attribute__((always_inline)) inline int fast_add(int a, int b) {\n    return a + b;\n}",
            "a + b",
            "a - b",
        ),
        (
            "static INLINE_HINT int helper(int x) { return x + 1; }\nstatic ATOMIC_QUAL unsigned long long counter = 0;\n",
            "declaration",
            "static ATOMIC_QUAL unsigned long long counter = 0;",
            "= 0",
            "= 1",
        ),
        (
            "struct Metrics {\n    ATOMIC_QUAL int active;\n    ATOMIC_QUAL long long processed;\n};\n",
            "struct_specifier",
            "struct Metrics {\n    ATOMIC_QUAL int active;\n    ATOMIC_QUAL long long processed;\n};",
            "processed",
            "completed",
        ),
        (
            "size_t copy_bytes(const void *const src, void *const dst, size_t len) {\n    return len;\n}\n",
            "parameter_declaration",
            "const void *const src",
            "return len;",
            "return len + 1;",
        ),
        (
            "int store_entry(void *ctx, const void *key OWNED_KEY, int flags);\n",
            "parameter_declaration",
            "const void *key OWNED_KEY",
            "flags",
            "mode",
        ),
        (
            "#if defined(ALIGN_HOT)\n__attribute__((aligned(64)))\n#endif\nsize_t compress_block(const void *const src, size_t n\n#if WITH_STATE\n    , StateBuf state\n#endif\n) {\n    if (1\n#if CHECK_RANGE\n        && n > 0\n#endif\n        && src != 0\n#if STRICT_MODE\n        && n < 1024\n#else\n        && n < 4096\n#endif\n    ) {\n        return n;\n    }\n    return 0;\n}\n",
            "function_definition",
            "__attribute__((aligned(64)))\n#endif\nsize_t compress_block(const void *const src, size_t n\n#if WITH_STATE\n    , StateBuf state\n#endif\n) {\n    if (1\n#if CHECK_RANGE\n        && n > 0\n#endif\n        && src != 0\n#if STRICT_MODE\n        && n < 1024\n#else\n        && n < 4096\n#endif\n    ) {\n        return n;\n    }\n    return 0;\n}",
            "4096",
            "8192",
        ),
        (
            "static const int a = 1,\n    __attribute__((deprecated))\n    b = 2;\n",
            "declaration",
            "static const int a = 1,\n    __attribute__((deprecated))\n    b = 2;",
            "b = 2",
            "b = 3",
        ),
        (
            "static const unsigned char table[4] = {\n#define ROW(x) x, x + 1\n    ROW(0), ROW(2)\n#undef ROW\n};\n",
            "declaration",
            "static const unsigned char table[4] = {\n#define ROW(x) x, x + 1\n    ROW(0), ROW(2)\n#undef ROW\n};",
            "ROW(2)",
            "ROW(4)",
        ),
    ] {
        assert_complete_edit(source, &[(kind, text)], old, new);
    }
}

#[test]
fn parser_new_auto_grows_for_dense_tables_while_with_limits_stays_strict() {
    let language = Language::c();
    let mut dense = String::from("static const char *const table[] = {\n");
    for i in 0..8_000 {
        dense.push_str(&format!("\"s{i}\", "));
        if i % 16 == 15 {
            dense.push('\n');
        }
    }
    dense.push_str("};\n");

    // Dense table needs >160k nodes, exceeding Limits::default().nodes (65_536)
    // and exceeding dense.len() * 3.
    let mut auto_parser = Parser::new(language);
    let tree = auto_parser.parse(&dense).unwrap();
    assert_eq!(tree.statistics().errors, 0);
    assert!(tree.nodes().len() > Limits::default().nodes as usize);
    assert_tree(&tree);

    // Explicit caller limits MUST still fail cleanly without auto-growing.
    let mut strict_parser = Parser::with_limits(language, Limits::default());
    let err = strict_parser
        .parse(&dense)
        .err()
        .expect("explicit limits must fail");
    assert!(
        err.to_string().contains("node arena exhausted"),
        "unexpected error: {err}",
    );

    // Limits::for_source_len scales proportionally above 16 KiB.
    assert_eq!(Limits::for_source_len(1024), Limits::default());
    let scaled = Limits::for_source_len(120_000);
    assert!(scaled.nodes >= 480_000);
    assert!(scaled.tokens >= 240_000);
}
