use ironoak::{PY_ASYNC_FUNCTION, PY_CLASS, PY_FUNCTION, PythonDeclaration, PythonIndexer};

fn declaration(
    source: &str,
    kind: u32,
    name: &str,
    start: &str,
    end: &str,
    lines: (u32, u32),
    parent: u32,
) -> PythonDeclaration {
    let start_byte = source.find(start).unwrap();
    let end_byte = source[start_byte..].find(end).unwrap() + start_byte + end.len();
    let name_offset = start.rfind(' ').unwrap() + 1;
    let name_start = start_byte + name_offset;
    PythonDeclaration {
        kind,
        name_start: name_start as u32,
        name_end: (name_start + name.len()) as u32,
        start_byte: start_byte as u32,
        end_byte: end_byte as u32,
        start_line: lines.0,
        end_line: lines.1,
        parent,
    }
}

#[test]
fn nested_classes_and_functions_use_nearest_parent() {
    let source = "class Outer:\n    def method(self):\n        class Inner:\n            pass\n        def nested():\n            pass\n";
    let mut indexer = PythonIndexer::new();
    let records = indexer.index(source).unwrap();
    assert_eq!(
        records.iter().map(|r| r.kind).collect::<Vec<_>>(),
        [PY_CLASS, PY_FUNCTION, PY_CLASS, PY_FUNCTION]
    );
    assert_eq!(
        records.iter().map(|r| r.parent).collect::<Vec<_>>(),
        [u32::MAX, 0, 1, 1]
    );
    assert_eq!(
        records.iter().map(|r| r.start_line).collect::<Vec<_>>(),
        [1, 2, 3, 5]
    );
    assert_eq!(
        records.iter().map(|r| r.end_line).collect::<Vec<_>>(),
        [6, 6, 4, 6]
    );
}

#[test]
fn decorators_between_siblings_do_not_extend_the_previous_declaration() {
    let source = "class C:\n    def first():\n        pass\n    @decorate\n    def second():\n        pass\n";
    let mut indexer = PythonIndexer::new();
    let records = indexer.index(source).unwrap();
    assert_eq!(records.len(), 3);
    assert_eq!(
        records[1],
        declaration(source, PY_FUNCTION, "first", "def first", "pass", (2, 3), 0)
    );
    assert_eq!(
        records[2],
        declaration(
            source,
            PY_FUNCTION,
            "second",
            "def second",
            "pass",
            (5, 6),
            0
        )
    );
}

#[test]
fn async_start_is_at_async_and_name_is_definition_name() {
    let source = "async def fetch(item):\n    return item\n";
    let mut indexer = PythonIndexer::new();
    assert_eq!(
        indexer.index(source).unwrap(),
        &[declaration(
            source,
            PY_ASYNC_FUNCTION,
            "fetch",
            "async def fetch",
            "return item",
            (1, 2),
            u32::MAX
        )]
    );
}

#[test]
fn multiline_headers_and_decorators_have_python_ast_spans() {
    let source = "@decorate\n@factory(\n    1,\n)\ndef build(\n    value,\n):  # header comment\n    return value  # trailing\n";
    let mut indexer = PythonIndexer::new();
    let records = indexer.index(source).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(
        records[0],
        declaration(
            source,
            PY_FUNCTION,
            "build",
            "def build",
            "return value",
            (5, 8),
            u32::MAX
        )
    );
}

#[test]
fn one_line_suite_and_eof_without_newline_end_at_last_code_byte() {
    let source = "def f(): return 1 # ignored";
    let mut indexer = PythonIndexer::new();
    assert_eq!(
        indexer.index(source).unwrap(),
        &[declaration(
            source,
            PY_FUNCTION,
            "f",
            "def f",
            "1",
            (1, 1),
            u32::MAX
        )]
    );
}

#[test]
fn strings_and_comments_do_not_create_declarations() {
    let source = "# def comment():\ns = 'def single()'\nt = r\"class Raw:\"\nu = '''def triple():\nclass Triple:\n'''\nv = f\"{value} def fstring()\"\n";
    let mut indexer = PythonIndexer::new();
    assert!(indexer.index(source).unwrap().is_empty());
}

#[test]
fn bracket_and_backslash_continuations_do_not_split_headers() {
    let source = "def first(\n    value,\n):\n    pass\ndef second(value, \\\n             other):\n    pass\n";
    let mut indexer = PythonIndexer::new();
    let records = indexer.index(source).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!((records[0].start_line, records[0].end_line), (1, 4));
    assert_eq!((records[1].start_line, records[1].end_line), (5, 7));
}

#[test]
fn crlf_lines_and_utf8_name_offsets_are_byte_based() {
    let source = "class Caf\u{e9}:\r\n    def na\u{ef}ve(self):\r\n        pass\r\n";
    let mut indexer = PythonIndexer::new();
    let records = indexer.index(source).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(
        &source[records[0].name_start as usize..records[0].name_end as usize],
        "Caf\u{e9}"
    );
    assert_eq!(
        &source[records[1].name_start as usize..records[1].name_end as usize],
        "na\u{ef}ve"
    );
    assert_eq!((records[1].start_line, records[1].end_line), (2, 3));
}

#[test]
fn tab_indentation_tracks_python_eight_column_stops() {
    let source = "class C:\n\tdef method(self):\n\t\tdef inner():\n\t\t\tpass\n";
    let mut indexer = PythonIndexer::new();
    let records = indexer.index(source).unwrap();
    assert_eq!(records.len(), 3);
    assert_eq!(
        [records[0].parent, records[1].parent, records[2].parent],
        [u32::MAX, 0, 1]
    );
}

#[test]
fn repeated_indexing_reuses_the_arena_and_returns_only_initialized_records() {
    let mut indexer = PythonIndexer::with_capacity(8, 8);
    let first = indexer.index("def first(): pass\n").unwrap().to_vec();
    assert_eq!(first.len(), 1);
    assert!(indexer.index("x = 1\n").unwrap().is_empty());
    assert_eq!(indexer.index("class Again: pass\n").unwrap().len(), 1);
}

#[test]
fn declaration_capacity_failure_returns_no_partial_index() {
    let mut indexer = PythonIndexer::with_capacity(1, 8);
    assert!(indexer.index("def a(): pass\ndef b(): pass\n").is_err());
}

#[test]
fn scope_capacity_failure_is_reported() {
    let mut indexer = PythonIndexer::with_capacity(8, 1);
    assert!(indexer.index("class C:\n    def f(self): pass\n").is_err());
}

#[test]
fn lexical_errors_return_no_partial_index_and_allow_reuse() {
    let mut indexer = PythonIndexer::new();
    for source in [
        "def broken():\n    value = '\n",
        "def broken():\n    value = ([1]\n",
        "def broken():\n\0",
    ] {
        assert!(indexer.index(source).is_err(), "accepted {source:?}");
        assert_eq!(indexer.index("def valid(): pass\n").unwrap().len(), 1);
    }
}

#[test]
fn raw_abi_capacity_errors_do_not_overwrite_guard_records() {
    use ironoak_abi::{
        NODE_CAPACITY, PythonIndexContext, PythonScope, STACK_CAPACITY, ironoak_python_index,
    };

    let declaration_guard = PythonDeclaration {
        kind: 91,
        ..PythonDeclaration::default()
    };
    let source = "def a(): pass\ndef b(): pass\n";
    let mut declarations = [PythonDeclaration::default(); 3];
    declarations[2] = declaration_guard;
    let mut scopes = [
        PythonScope {
            indent: 0,
            declaration: 0,
        },
        PythonScope {
            indent: 77,
            declaration: 88,
        },
    ];
    let mut context = PythonIndexContext {
        source: source.as_ptr(),
        source_len: source.len() as u64,
        declarations: declarations.as_mut_ptr(),
        capacity: 1,
        count: 0,
        scopes: scopes.as_mut_ptr(),
        scope_capacity: 2,
        status: 0,
        error_byte: u32::MAX,
        reserved: 0,
    };
    let status = unsafe { ironoak_python_index(&mut context) };
    assert_eq!(status, NODE_CAPACITY);
    assert!(context.count <= context.capacity);
    assert_eq!(declarations[2].kind, declaration_guard.kind);

    let source = "class C:\n    def f(self): pass\n";
    context.source = source.as_ptr();
    context.source_len = source.len() as u64;
    context.declarations = declarations.as_mut_ptr();
    context.capacity = 2;
    context.count = 0;
    context.scopes = scopes.as_mut_ptr();
    context.scope_capacity = 1;
    context.status = 0;
    let status = unsafe { ironoak_python_index(&mut context) };
    assert_eq!(status, STACK_CAPACITY);
    assert!(context.count <= context.capacity);
    assert_eq!(scopes[1].indent, 77);
    assert_eq!(scopes[1].declaration, 88);
    assert_eq!(declarations[2].kind, declaration_guard.kind);
}
