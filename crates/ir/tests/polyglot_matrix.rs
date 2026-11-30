//! Comprehensive 23-language Semantic IR, CFG, intra-procedural taint, and `.ioq` DSL test matrix.

use ironoak_ir::{
    BlockKind, EdgeKind, FileId, SymbolKind, WorkspaceIr, eval_dsl, lower_source, parse_dsl,
};

fn lower_clean(id: u32, path: &str, lang: &'static str, src: &str) -> ironoak_ir::FileIr {
    let ir = lower_source(FileId(id), path, lang, src)
        .unwrap_or_else(|e| panic!("failed to lower {lang} ({path}): {e}"));
    assert_eq!(
        ir.parse_errors, 0,
        "{lang} ({path}) had {} parse errors",
        ir.parse_errors
    );
    ir
}

#[test]
fn lowers_all_23_builtin_languages_with_zero_parse_errors() {
    let cases: &[(&str, &'static str, &str)] = &[
        (
            "sys/mod.rs",
            "rust",
            r#"
use std::process::Command;
pub struct Runner { pub name: String }
impl Runner {
    pub fn run(&self, arg: &str) -> i32 {
        let cmd = arg.trim();
        let _ = Command::new("sh").arg(cmd);
        0
    }
}
"#,
        ),
        (
            "sys/native.c",
            "c",
            r#"
#include <stdlib.h>
struct Job { int id; };
int execute_job(const char *cmd) {
    const char *q = cmd;
    return system(q);
}
"#,
        ),
        (
            "sys/engine.cpp",
            "cpp",
            r#"
#include <string>
namespace core {
class Engine {
public:
    int run(const char *cmd) {
        return system(cmd);
    }
};
}
"#,
        ),
        (
            "sys/server.go",
            "go",
            r#"
package server
import "os/exec"
type Handler struct { Name string }
func (h *Handler) Serve(cmd string) {
    arg := cmd
    exec.Command("sh", "-c", arg)
}
"#,
        ),
        (
            "sys/client.swift",
            "swift",
            r#"
import Foundation
struct ApiClient {
    func fetch(url: String) -> String {
        let target = url
        return openUrl(target)
    }
}
"#,
        ),
        (
            "sys/runtime.S",
            "asm",
            r#"
.globl _ironoak_demo
_ironoak_demo:
    bl _helper_fn
    ret
_helper_fn:
    ret
"#,
        ),
        (
            "web/app.py",
            "python",
            r#"
import subprocess
class Worker:
    def dispatch(self, payload):
        cmd = payload.strip()
        return subprocess.run(cmd)
"#,
        ),
        (
            "web/api.ts",
            "typescript",
            r#"
import { exec } from "child_process";
export class ApiService {
    run(input: string): void {
        const q = input;
        exec(q);
    }
}
"#,
        ),
        (
            "web/routes.js",
            "javascript",
            r#"
import { exec } from "child_process";
export function handleRoute(userInput) {
    const cmd = userInput;
    return exec(cmd);
}
"#,
        ),
        (
            "web/controller.php",
            "php",
            r#"<?php
namespace App\Http;
use App\Services\Shell;
class JobController {
    public function run($cmd) {
        $q = $cmd;
        return shell_exec($q);
    }
}
"#,
        ),
        (
            "web/pure.php",
            "php_only",
            r#"
namespace App\Pure;
class PureRunner {
    public function execCmd($cmd) {
        return system($cmd);
    }
}
"#,
        ),
        (
            "jvm/Service.java",
            "java",
            r#"
package com.example;
import java.lang.Runtime;
public class Service {
    public void invoke(String cmd) {
        String q = cmd;
        exec(q);
    }
}
"#,
        ),
        (
            "clr/Service.cs",
            "csharp",
            r#"
using System.Diagnostics;
namespace App.Services {
    public class Runner {
        public void Execute(string cmd) {
            var q = cmd;
            Process.Start(q);
        }
    }
}
"#,
        ),
        (
            "jvm/Client.kt",
            "kotlin",
            r#"
package com.example.net
import kotlin.io.println
class NetClient {
    fun send(cmd: String) {
        val q = cmd
        execute(q)
    }
}
"#,
        ),
        (
            "web/worker.rb",
            "ruby",
            r#"
require "open3"
class JobWorker
  def perform(cmd)
    q = cmd
    system(q)
  end
end
"#,
        ),
        (
            "ops/deploy.sh",
            "bash",
            r#"
source ./lib.sh
deploy_app() {
    eval "$1"
}
deploy_app "release"
"#,
        ),
        (
            "db/schema.sql",
            "sql",
            r#"
CREATE TABLE users (id INT PRIMARY KEY, email TEXT);
CREATE VIEW active_users AS SELECT id, email FROM users;
SELECT count(id) FROM active_users;
"#,
        ),
        (
            "ui/index.html",
            "html",
            r#"<!doctype html>
<html>
  <head><script src="https://cdn.example.com/app.js"></script></head>
  <body><a href="/home">Home</a></body>
</html>
"#,
        ),
        (
            "cfg/config.json",
            "json",
            r#"{"service": "ironoak", "ports": [8080, 8443], "tls": {"enabled": true}}"#,
        ),
        (
            "cfg/Cargo.toml",
            "toml",
            r#"
[package]
name = "demo"
version = "0.1.0"
[dependencies]
ironoak = "0.1"
"#,
        ),
        (
            "infra/main.tf",
            "hcl",
            r#"
resource "aws_s3_bucket" "audit_logs" {
  bucket = lower("PROD-AUDIT")
}
"#,
        ),
        (
            "ci/build.yml",
            "yaml",
            r#"
name: CI
on: [push]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo test
"#,
        ),
        (
            "ops/Dockerfile",
            "dockerfile",
            r#"
FROM rust:1.88-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release
FROM debian:bookworm-slim
COPY --from=builder /app/target/release/app /usr/local/bin/app
ENTRYPOINT ["/usr/local/bin/app"]
"#,
        ),
    ];

    assert_eq!(cases.len(), 23, "must test all 23 Ironoak language modes");

    let mut files = Vec::with_capacity(cases.len());
    for (idx, &(path, lang, src)) in cases.iter().enumerate() {
        let ir = lower_clean(idx as u32, path, lang, src);
        // Every non-trivial language must emit at least one IR entity (symbol, import, call, or string).
        let total_entities =
            ir.symbols.len() + ir.imports.len() + ir.calls.len() + ir.strings.len();
        assert!(
            total_entities > 0,
            "{lang} ({path}) emitted zero IR entities"
        );
        // Every symbol span must stay within source byte bounds.
        for sym in &ir.symbols {
            assert!(
                sym.span.end_byte as usize <= src.len()
                    && sym.span.start_byte <= sym.span.end_byte
                    && sym.span.start_line >= 1,
                "invalid symbol span in {lang}: {:?}",
                sym
            );
        }
        files.push(ir);
    }

    let ws = WorkspaceIr::new(files);
    assert_eq!(ws.files.len(), 23);

    // Verify `file` target query returns all 23 files cleanly.
    let rep = eval_dsl(&ws, "query all_files: match file select lang, path").unwrap();
    assert_eq!(rep[0].matches.len(), 23);

    // Verify string literals inside calls have `enclosing_call` attached.
    let rust_ir = &ws.files[0];
    assert!(
        rust_ir
            .strings
            .iter()
            .any(|s| s.value == "sh" && s.enclosing_call.is_some()),
        "expected string literal \"sh\" to link to enclosing Command::new call"
    );
}

#[test]
fn cfg_tracks_branches_loops_and_early_returns() {
    let py = lower_clean(
        0,
        "cfg_test.py",
        "python",
        r#"
def process(items, flag):
    acc = 0
    if flag:
        return acc
    else:
        acc = compute(items)
    for item in items:
        sink(item)
    return acc
"#,
    );

    assert_eq!(py.cfgs.len(), 1, "expected 1 function CFG");
    let cfg = &py.cfgs[0];
    assert!(
        cfg.blocks.iter().any(|b| b.kind == BlockKind::Branch),
        "expected Branch block in CFG"
    );
    assert!(
        cfg.blocks.iter().any(|b| b.kind == BlockKind::LoopHeader),
        "expected LoopHeader block in CFG"
    );
    assert!(
        cfg.blocks.iter().any(|b| b.kind == BlockKind::Return),
        "expected Return block in CFG"
    );
    let has_edge = |kind: EdgeKind| {
        cfg.blocks
            .iter()
            .flat_map(|b| b.successors.iter())
            .any(|e| e.kind == kind)
    };
    assert!(has_edge(EdgeKind::TrueBranch), "expected TrueBranch edge");
    assert!(has_edge(EdgeKind::FalseBranch), "expected FalseBranch edge");
    assert!(has_edge(EdgeKind::LoopBack), "expected LoopBack edge");
    assert!(has_edge(EdgeKind::Return), "expected Return edge");
}

#[test]
fn intra_taint_distinguishes_sanitized_partial_sanitized_and_literal_sinks() {
    let py = lower_clean(
        0,
        "taint_cases.py",
        "python",
        r#"
def direct_vuln(user_cmd):
    step1 = user_cmd
    step2 = build(step1)
    return system(step2)

def fully_sanitized(user_cmd):
    clean = sanitize(user_cmd)
    return system(clean)

def partial_branch_vuln(user_cmd, mode):
    cmd = user_cmd
    if mode:
        cmd = sanitize(cmd)
    return system(cmd)

def safe_constant_only(user_cmd):
    fixed = "ls -la"
    return system(fixed)
"#,
    );

    let ws = WorkspaceIr::new(vec![py]);
    let reports = eval_dsl(
        &ws,
        r#"
rule cmd_injection:
    severity critical
    message "Unsanitized parameter reaches system()"
    flow
        from binding where kind == param
        through not call where callee_name == "sanitize"
        to call where callee_name == "system"
"#,
    )
    .unwrap();

    let hit_fns: Vec<&str> = reports[0]
        .matches
        .iter()
        .map(|m| m.fields[0].1.as_str())
        .collect();
    assert!(
        hit_fns.contains(&"direct_vuln"),
        "expected multi-hop taint hit on direct_vuln; got {hit_fns:?}"
    );
    assert!(
        hit_fns.contains(&"partial_branch_vuln"),
        "expected taint hit when sanitizer only runs on one branch; got {hit_fns:?}"
    );
    assert!(
        !hit_fns.contains(&"fully_sanitized"),
        "fully_sanitized must not be flagged; got {hit_fns:?}"
    );
    assert!(
        !hit_fns.contains(&"safe_constant_only"),
        "safe_constant_only uses a constant string and must not be flagged; got {hit_fns:?}"
    );
}

#[test]
fn polyglot_taint_tracks_across_java_csharp_kotlin_swift_ruby_php_and_js() {
    let files = vec![
        lower_clean(
            0,
            "A.java",
            "java",
            r#"
class A {
    void bad(String cmd) {
        String q = cmd;
        exec(q);
    }
    void good(String cmd) {
        String q = escape(cmd);
        exec(q);
    }
}
"#,
        ),
        lower_clean(
            1,
            "B.cs",
            "csharp",
            r#"
class B {
    void Bad(string cmd) {
        var q = cmd;
        RunShell(q);
    }
}
"#,
        ),
        lower_clean(
            2,
            "C.kt",
            "kotlin",
            r#"
class C {
    fun bad(cmd: String) {
        val q = cmd
        exec(q)
    }
}
"#,
        ),
        lower_clean(
            3,
            "D.swift",
            "swift",
            r#"
struct D {
    func bad(cmd: String) {
        let q = cmd
        exec(q)
    }
}
"#,
        ),
        lower_clean(
            4,
            "e.rb",
            "ruby",
            r#"
class E
  def bad(cmd)
    q = cmd
    system(q)
  end
end
"#,
        ),
        lower_clean(
            5,
            "f.php",
            "php",
            r#"<?php
function bad_php($cmd) {
    $q = $cmd;
    shell_exec($q);
}
"#,
        ),
        lower_clean(
            6,
            "g.js",
            "javascript",
            r#"
function badJs(cmd) {
    const q = cmd;
    exec(q);
}
"#,
        ),
    ];

    let ws = WorkspaceIr::new(files);
    let reports = eval_dsl(
        &ws,
        r#"
rule multi_lang_sink:
    severity high
    message "Param reaches command sink"
    flow
        from binding where kind == param
        through not call where callee_name == "escape"
        to call where callee_name in ["exec", "RunShell", "system", "shell_exec"]
"#,
    )
    .unwrap();

    let hits: Vec<&str> = reports[0]
        .matches
        .iter()
        .map(|m| m.fields[0].1.as_str())
        .collect();
    assert!(hits.contains(&"A.bad"), "missing java hit: {hits:?}");
    assert!(
        !hits.contains(&"A.good"),
        "false positive on A.good: {hits:?}"
    );
    assert!(hits.contains(&"B.Bad"), "missing csharp hit: {hits:?}");
    assert!(hits.contains(&"C.bad"), "missing kotlin hit: {hits:?}");
    assert!(hits.contains(&"D.bad"), "missing swift hit: {hits:?}");
    assert!(hits.contains(&"E.bad"), "missing ruby hit: {hits:?}");
    assert!(hits.contains(&"bad_php"), "missing php hit: {hits:?}");
    assert!(hits.contains(&"badJs"), "missing javascript hit: {hits:?}");
}

#[test]
fn dsl_queries_predicates_limits_rules_and_error_diagnostics() {
    let rs = lower_clean(
        0,
        "src/net.rs",
        "rust",
        r#"
use std::net::TcpStream;
pub unsafe fn connect_raw(host: &str) {
    let url = "http://internal.local/api";
    let _ = TcpStream::connect(host);
    log_msg(url);
}
fn helper_internal() {}
"#,
    );
    let ws = WorkspaceIr::new(vec![rs]);

    let dsl = r#"
# Multi-statement query + rule program
query unsafe_pub_fns:
    match symbol
    where lang == "rust" and kind == function and visibility == public and has_modifier(unsafe)
    select name, visibility

query internal_urls:
    match string
    where value starts_with "http://" and value contains "internal"
    select value
    limit 1

query tcp_imports:
    match import
    where module ends_with "TcpStream"
    select module

rule no_http_literal:
    severity medium
    message "Plaintext HTTP URL detected"
    match string
    where value starts_with "http://" and not (value contains "localhost")
"#;

    let reports = eval_dsl(&ws, dsl).unwrap();
    assert_eq!(reports.len(), 4);
    assert_eq!(reports[0].matches.len(), 1);
    assert_eq!(reports[0].matches[0].fields[0].1, "connect_raw");
    assert_eq!(reports[1].matches.len(), 1);
    assert_eq!(
        reports[1].matches[0].fields[0].1,
        "http://internal.local/api"
    );
    assert_eq!(reports[2].matches.len(), 1);
    assert_eq!(reports[3].matches.len(), 1);
    assert!(reports[3].format_table().contains("no_http_literal"));
    assert!(reports[3].format_json().contains("\"severity\":\"medium\""));

    // Verify unknown language returns clean Error.
    assert!(lower_source(FileId(99), "x.unk", "unknown_lang", "").is_err());

    // Verify malformed DSL queries produce structured DslError diagnostics.
    for bad in [
        "query q: match unknown_target",
        "query q match symbol",
        "query q: match symbol where name ==",
        "query q: match symbol where name == \"unterminated",
        "rule r: severity bogus match symbol",
        "bogus_stmt foo:",
    ] {
        assert!(
            parse_dsl(bad).is_err(),
            "expected DSL parse error for: {bad}"
        );
    }

    // Verify WorkspaceIr symbol kinds are populated properly.
    assert!(
        ws.files[0]
            .symbols
            .iter()
            .any(|s| s.kind == SymbolKind::Function && s.name == "helper_internal")
    );
}
