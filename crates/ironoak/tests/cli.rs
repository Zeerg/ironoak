use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

#[test]
fn structural_python_index_does_not_claim_syntax_validation() {
    let output = run(
        &["--index-python", "--stats"],
        b"class Example:\n    async def method(self): pass\n",
    );
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("kind\tname\tstart_byte"));
    assert!(text.contains("ClassDef\tExample\t0\t"));
    assert!(text.contains("AsyncFunctionDef\tmethod\t19\t"));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("syntax_validation=false")
    );
    assert_eq!(
        run(&["--index-python", "--language", "python"], b"")
            .status
            .code(),
        Some(2)
    );
}

fn run(arguments: &[&str], source: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ironoak"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(source).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn stdin_and_exit_codes() {
    let valid = run(&["--stats", "-"], b"[1,true]");
    assert_eq!(valid.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&valid.stdout).starts_with("(document "));
    assert!(String::from_utf8_lossy(&valid.stderr).contains("errors=0"));
    let invalid = run(&[], b"[1,,2]");
    assert_eq!(invalid.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("syntax error at bytes"));
    assert_eq!(run(&[], &[0xff]).status.code(), Some(2));
}

#[test]
fn invalid_options_and_extension_paths_fail_cleanly() {
    for arguments in [
        vec!["--unknown"],
        vec!["--grammar"],
        vec!["--grammar", "./no-such-ironoak-library"],
        vec!["--language"],
        vec!["--language", "unknown"],
        vec!["--language", "bash", "--grammar", "./unused"],
    ] {
        let result = run(&arguments, b"");
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).starts_with("ironoak: "));
    }
    assert_eq!(run(&["--help"], b"").status.code(), Some(0));
}

#[test]
fn bash_language_selection() {
    let valid = run(
        &["--language", "bash", "--stats"],
        b"printf '%s\\n' hello | cat\n",
    );
    assert_eq!(
        valid.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    assert!(String::from_utf8_lossy(&valid.stdout).contains("simple_command"));
    let invalid = run(&["--language", "bash"], b"echo hello &&");
    assert_eq!(invalid.status.code(), Some(1));
    assert_eq!(run(&["--language", "json"], b"null").status.code(), Some(0));
}

fn assert_language_selection(language: &str, valid: &str, invalid: &str) {
    let output = run(&["--language", language, "--stats"], valid.as_bytes());
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("errors=0"));
    assert_eq!(
        run(&["--language", language], invalid.as_bytes())
            .status
            .code(),
        Some(1)
    );
}

#[test]
fn python_language_selection() {
    assert_language_selection("python", "def f():\n    return 1\n", "if True:\npass\n");
}

#[test]
fn rust_language_selection() {
    assert_language_selection(
        "rust",
        "fn main() { let value = 1; }",
        "fn main() { let value = ; }",
    );
}

#[test]
fn php_language_selection() {
    assert_language_selection("php", "<?php $value = 1; ?>", "<?php $value = ; ?>");
}

#[test]
fn typescript_language_selection() {
    assert_language_selection(
        "typescript",
        "let value: number = 1;",
        "let value: number = ;",
    );
}

#[test]
fn go_c_sql_html_and_toml_language_selection() {
    assert_language_selection(
        "go",
        "package main\nfunc main() {\n    x := 1\n}\n",
        "package main\nfunc main( {\n}\n",
    );
    assert_language_selection(
        "c",
        "int main(void) { return 0; }\n",
        "int main(void) { int x = ; }\n",
    );
    assert_language_selection(
        "sql",
        "SELECT id, email FROM users WHERE active = TRUE;\n",
        "SELECT FROM WHERE;\n",
    );
    assert_language_selection(
        "html",
        "<!DOCTYPE html><html><body><h1>Hello</h1></body></html>\n",
        "<div class=></div>\n",
    );
    assert_language_selection(
        "toml",
        "[package]\nname = \"ironoak\"\nversion = \"0.1.0\"\n",
        "[package\nname = \"ironoak\"\n",
    );
    assert_language_selection(
        "hcl",
        "resource \"aws_vpc\" \"main\" {\n  cidr_block = \"10.0.0.0/16\"\n}\n",
        "resource \"aws_vpc\" \"main\" {\n  cidr_block =\n}\n",
    );
    assert_language_selection(
        "asm",
        ".text\nmain:\n    mov x0, #0\n    ret\n",
        "main:\n    mov x0, [sp\n",
    );
    assert_language_selection(
        "yaml",
        "name: CI\njobs:\n  build:\n    runs-on: ${{ matrix.os }}\n",
        "runs-on: [ubuntu-latest\n",
    );
    assert_language_selection(
        "dockerfile",
        "FROM rust:1.85 AS builder\nRUN cargo test\n",
        "CMD [\"echo\", \"unterminated\"\n",
    );
    assert_language_selection(
        "ruby",
        "class App\n  def run = puts('ok')\nend\n",
        "class App\n  def run\n",
    );
    assert_language_selection(
        "kotlin",
        "package demo\nfun main() { println(\"hi\") }\n",
        "fun main( {\n",
    );
    assert_language_selection(
        "swift",
        "struct App { func run() { print(\"ok\") } }\n",
        "func run( {\n",
    );
}

#[test]
fn cli_query_and_precompiled_grammar_save_and_load() {
    let query_out = run(
        &[
            "--language",
            "json",
            "--query",
            "(pair (string) @k (value (number) @v))",
        ],
        b"{\n  \"port\": 8080\n}\n",
    );
    assert_eq!(query_out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&query_out.stdout);
    assert!(stdout.starts_with("pattern\tcapture\tkind\tstart_byte"));
    assert!(stdout.contains("0\tk\tstring\t4\t10\t1\t2\t\"port\""));
    assert!(stdout.contains("0\tv\tnumber\t12\t16\t1\t10\t8080"));

    let temp_path =
        std::env::temp_dir().join(format!("ironoak_test_toml_{}.asastg", std::process::id()));
    let temp_str = temp_path.to_str().unwrap();
    let save_out = run(&["--language", "toml", "--save-grammar", temp_str], b"");
    assert_eq!(save_out.status.code(), Some(0));
    assert!(temp_path.exists());

    let load_out = run(
        &["--load-grammar", temp_str, "-"],
        b"[server]\nport = 8080\n",
    );
    let _ = std::fs::remove_file(&temp_path);
    assert_eq!(load_out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&load_out.stdout).contains("(table "));
}
