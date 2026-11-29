use ironoak_ir::{
    FileId, WalkOptions, WorkspaceIr, eval_dsl, lower_directory, lower_source, parse_dsl,
};

#[test]
fn polyglot_lowering_covers_core_languages_and_cfg_taint() {
    let files = vec![
        lower_source(
            FileId(0),
            "app/mod.rs",
            "rust",
            r#"
use std::fs;
mod sys {
    pub unsafe fn open(path: &str) -> i32 {
        let resolved = path.trim();
        let _ = fs::read(resolved);
        0
    }
}
"#,
        )
        .unwrap(),
        lower_source(
            FileId(1),
            "app/service.py",
            "python",
            r#"
import subprocess
class Runner:
    def exec_user(self, cmd: str):
        full = "sh -c " + cmd
        if full:
            return subprocess.run(full)
        return 0

    def exec_safe(self, cmd: str):
        safe = quote(cmd)
        return subprocess.run(safe)
"#,
        )
        .unwrap(),
        lower_source(
            FileId(2),
            "app/api.ts",
            "typescript",
            r#"
import { exec } from "child_process";
export class Api {
    handle(input: string): void {
        const q = buildQuery(input);
        exec(q);
    }
}
"#,
        )
        .unwrap(),
        lower_source(
            FileId(3),
            "app/server.go",
            "go",
            r#"
package main
import "os/exec"
func Handle(cmd string) {
    c := cmd
    exec.Command("sh", "-c", c)
}
"#,
        )
        .unwrap(),
        lower_source(
            FileId(4),
            "app/native.c",
            "c",
            r#"
#include <stdlib.h>
int run_cmd(const char *cmd) {
    const char *p = cmd;
    return system(p);
}
"#,
        )
        .unwrap(),
        lower_source(
            FileId(5),
            "infra/main.hcl",
            "hcl",
            r#"
resource "aws_s3_bucket" "logs" {
    bucket = lower("PROD-LOGS")
}
"#,
        )
        .unwrap(),
        lower_source(
            FileId(6),
            "scripts/deploy.sh",
            "bash",
            r#"
source ./env.sh
deploy() {
    eval "$1"
}
"#,
        )
        .unwrap(),
    ];

    for f in &files {
        assert_eq!(f.parse_errors, 0, "parse errors in {}", f.path);
    }

    let ws = WorkspaceIr::new(files);

    // Qualified module symbol in Rust (`sys::open`).
    let q_mod = eval_dsl(
        &ws,
        r#"query rust_sys: match symbol where lang == "rust" and qualified_name == "sys::open" select qualified_name, visibility"#,
    )
    .unwrap();
    assert_eq!(q_mod[0].matches.len(), 1);
    assert_eq!(q_mod[0].matches[0].fields[0].1, "sys::open");
    assert_eq!(q_mod[0].matches[0].fields[1].1, "public");

    // Cross-language intra-procedural taint rule across Python, TS, Go, and C.
    let taint = eval_dsl(
        &ws,
        r#"
rule polyglot_cmd_injection:
    severity critical
    message "Parameter reaches command sink"
    flow
        from binding where kind == param
        through not call where callee_name == "quote"
        to call where callee_name in ["run", "exec", "Command", "system"]
"#,
    )
    .unwrap();
    assert_eq!(taint[0].matches.len(), 4, "{}", taint[0].format_table());
    let funcs: Vec<&str> = taint[0]
        .matches
        .iter()
        .map(|m| m.fields[0].1.as_str())
        .collect();
    assert!(funcs.contains(&"Runner.exec_user"));
    assert!(!funcs.contains(&"Runner.exec_safe"));
    assert!(funcs.contains(&"Api.handle"));
    assert!(funcs.contains(&"Handle"));
    assert!(funcs.contains(&"run_cmd"));

    // Verify JSON formatting is well-formed and contains trace entries.
    let json = taint[0].format_json();
    assert!(json.starts_with("{\"name\":\"polyglot_cmd_injection\""));
    assert!(json.contains("\"trace\":["));

    // Verify DSL error diagnostics on malformed queries.
    let err = parse_dsl("query bad: match bogus_target").unwrap_err();
    assert!(err.message.contains("unknown target"));
}

#[test]
fn dogfoods_ironoak_assembly_runtimes_for_abi_export_parity() {
    let asm_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ironoak/asm");
    let opts = WalkOptions {
        languages: Some(vec!["asm".into()]),
        ..WalkOptions::default()
    };
    let ws = lower_directory(&asm_dir, &opts).unwrap();
    assert_eq!(ws.files.len(), 4);
    for f in &ws.files {
        assert_eq!(f.parse_errors, 0, "{} had parse errors", f.path);
    }

    let reports = eval_dsl(
        &ws,
        r#"
query exported_asm_entries:
    match symbol
    where lang == "asm" and kind == label and has_modifier(exported)
    select path, name
"#,
    )
    .unwrap();

    let mut arm_exports: Vec<String> = Vec::new();
    let mut x86_exports: Vec<String> = Vec::new();
    for m in &reports[0].matches {
        let path = &m.fields[0].1;
        let name = m.fields[1].1.clone();
        if path.contains("x86_64") {
            x86_exports.push(name);
        } else {
            arm_exports.push(name);
        }
    }
    arm_exports.sort();
    x86_exports.sort();
    assert_eq!(arm_exports.len(), 8);
    assert_eq!(
        arm_exports, x86_exports,
        "AArch64 and x86_64 runtimes must export identical public ABI symbols"
    );
}
