use std::{env, path::PathBuf, process::Command};

fn main() {
    let target = env::var("TARGET").unwrap();
    if !target.starts_with("aarch64-")
        || !(target.contains("apple-darwin") || target.contains("linux"))
    {
        panic!(
            "asast requires an AArch64 macOS or Linux target; there is no non-assembly fallback"
        );
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let archive = out.join("libasast_runtime.a");
    let mut objects = Vec::new();
    for name in ["aarch64", "python_index"] {
        let source = format!("asm/{name}.S");
        let object = out.join(format!("{name}.o"));
        let mut cc = Command::new(env::var("CC").unwrap_or_else(|_| "clang".into()));
        cc.args(["-c", "-x", "assembler-with-cpp", &source, "-o"])
            .arg(&object);
        if target.contains("apple-darwin") {
            cc.args(["-arch", "arm64"]);
        } else {
            cc.arg(format!("--target={target}"));
        }
        assert!(
            cc.status().expect("run the C assembler").success(),
            "assembly failed"
        );
        objects.push(object);
        println!("cargo:rerun-if-changed={source}");
    }
    // `ar crs` keeps stale members after an object rename. Build a fresh archive.
    if archive.exists() {
        std::fs::remove_file(&archive).expect("replace the runtime archive");
    }
    assert!(
        Command::new(env::var("AR").unwrap_or_else(|_| "ar".into()))
            .arg("crs")
            .arg(&archive)
            .args(&objects)
            .status()
            .expect("run ar")
            .success(),
        "archive failed"
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=asast_runtime");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
}
