use std::{env, fs, io::ErrorKind, path::PathBuf, process::Command};

fn main() {
    let target = env::var("TARGET").unwrap();
    let is_apple = target.contains("apple-darwin");
    let is_linux = target.contains("linux");
    let is_windows = target.contains("windows");
    let is_msvc = target.contains("windows-msvc");

    let (arch, sources): (&str, &[&str]) = if target.starts_with("aarch64-")
        && (is_apple || is_linux)
    {
        ("arm64", &["aarch64", "python_index"])
    } else if target.starts_with("x86_64-") && (is_apple || is_linux || is_windows) {
        ("x86_64", &["x86_64", "python_index_x86_64"])
    } else {
        panic!(
            "ironoak requires an AArch64 (macOS/Linux) or x86_64 (macOS/Linux/Windows) target; there is no non-assembly fallback (got {target})"
        );
    };

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // Precompile all built-in grammar tables in parallel into compact IRONOAK2 RLE images
    // so runtime Language::*() cold boot skips NFA/DFA + LR(1) construction completely.
    precompile_grammars(&out);

    let archive = out.join(if is_msvc {
        "ironoak_runtime.lib"
    } else {
        "libironoak_runtime.a"
    });
    let compiler = env::var("CC")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| {
            if is_windows {
                find_tool(
                    &[
                        "clang.exe",
                        "clang",
                        "clang-cl.exe",
                        "clang-cl",
                        "gcc.exe",
                        "gcc",
                    ],
                    &[
                        r"C:\Program Files\LLVM\bin\clang.exe",
                        r"C:\Program Files\LLVM\bin\clang-cl.exe",
                    ],
                )
                .unwrap_or_else(|| "clang".into())
            } else {
                "clang".into()
            }
        });
    let compiler_name = PathBuf::from(&compiler)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let compiler_is_clang_cl = compiler_name.starts_with("clang-cl");
    let compiler_is_clang = compiler_name.contains("clang");

    let mut objects = Vec::new();
    for name in sources {
        let source = format!("asm/{name}.S");
        let object = out.join(if is_msvc {
            format!("{name}.obj")
        } else {
            format!("{name}.o")
        });
        let mut cc = Command::new(&compiler);
        if compiler_is_clang_cl {
            cc.arg("/c")
                .arg(format!("--target={target}"))
                .arg(&source)
                .arg(format!("/Fo{}", object.display()));
        } else {
            cc.args(["-c", "-x", "assembler-with-cpp", &source, "-o"])
                .arg(&object);
            if is_apple && (compiler_is_clang || compiler_name == "cc") {
                cc.args(["-arch", arch]);
            } else if compiler_is_clang {
                cc.arg(format!("--target={target}"));
            }
        }
        let status = cc.status().unwrap_or_else(|err| {
            if err.kind() == ErrorKind::NotFound && is_windows {
                panic!(
                    "failed to find `{compiler}` to assemble `{source}` for `{target}`. \
                     Windows builds require Clang (e.g. `winget install LLVM.LLVM` or the \
                     Visual Studio \"C++ Clang Compiler for Windows\" component), or set `CC` \
                     to a GAS-compatible assembler."
                );
            }
            panic!("failed to run `{compiler}` for `{source}` ({target}): {err}");
        });
        assert!(status.success(), "assembly failed for {source} ({target})");
        objects.push(object);
        println!("cargo:rerun-if-changed={source}");
    }

    // `ar crs` keeps stale members after an object rename. Build a fresh archive.
    if archive.exists() {
        fs::remove_file(&archive).expect("replace the runtime archive");
    }

    let archiver = env::var("AR")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| {
            if is_msvc {
                find_tool(
                    &[
                        "llvm-lib.exe",
                        "llvm-lib",
                        "lib.exe",
                        "llvm-ar.exe",
                        "llvm-ar",
                        "ar.exe",
                        "ar",
                    ],
                    &[
                        r"C:\Program Files\LLVM\bin\llvm-lib.exe",
                        r"C:\Program Files\LLVM\bin\llvm-ar.exe",
                    ],
                )
                .unwrap_or_else(|| "ar".into())
            } else if is_windows {
                find_tool(
                    &["ar.exe", "ar", "llvm-ar.exe", "llvm-ar"],
                    &[r"C:\Program Files\LLVM\bin\llvm-ar.exe"],
                )
                .unwrap_or_else(|| "ar".into())
            } else {
                "ar".into()
            }
        });
    let archiver_is_lib = PathBuf::from(&archiver)
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| {
            let lower = n.to_ascii_lowercase();
            lower == "lib" || lower == "lib.exe" || lower.starts_with("llvm-lib")
        });

    let mut ar_cmd = Command::new(&archiver);
    if archiver_is_lib {
        ar_cmd
            .arg("/NOLOGO")
            .arg(format!("/OUT:{}", archive.display()))
            .args(&objects);
    } else {
        ar_cmd.arg("crs").arg(&archive).args(&objects);
    }
    let ar_status = ar_cmd.status().unwrap_or_else(|err| {
        if err.kind() == ErrorKind::NotFound && is_windows {
            panic!(
                "failed to find archiver `{archiver}` for `{target}`. \
                 Install LLVM (`llvm-lib`) or MSVC Build Tools (`lib.exe`), or set `AR`."
            );
        }
        panic!("failed to run archiver `{archiver}` ({target}): {err}");
    });
    assert!(ar_status.success(), "archive failed");

    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=ironoak_runtime");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=AR");
}

fn precompile_grammars(out: &std::path::Path) {
    type Builder = (&'static str, fn() -> &'static ironoak_grammar::OwnedGrammar);
    let jobs: &[Builder] = &[
        ("c", ironoak_c::tables),
        ("cpp", ironoak_cpp::tables),
        ("typescript", ironoak_typescript::tables),
        ("javascript", ironoak_typescript::javascript_tables),
        ("csharp", ironoak_csharp::owned_grammar),
        ("php", ironoak_php::mixed_tables),
        ("php_only", ironoak_php::php_only_tables),
        ("rust", ironoak_rust::tables),
        ("go", ironoak_go::tables),
        ("java", ironoak_java::tables),
        ("python", ironoak_python::tables),
        ("bash", ironoak_bash::tables),
        ("sql", ironoak_sql::tables),
        ("html", ironoak_html::tables),
        ("toml", ironoak_toml::tables),
        ("hcl", ironoak_hcl::tables),
        ("asm", ironoak_asm::tables),
        ("yaml", ironoak_yaml::tables),
        ("dockerfile", ironoak_dockerfile::tables),
        ("ruby", ironoak_ruby::tables),
        ("kotlin", ironoak_kotlin::tables),
        ("swift", ironoak_swift::tables),
        ("json", ironoak_json::tables),
    ];

    let workers = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(4)
        .min(jobs.len());
    let next_job = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..workers {
            let next_job = &next_job;
            s.spawn(move || {
                loop {
                    let idx = next_job.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if idx >= jobs.len() {
                        break;
                    }
                    let (name, build_fn) = jobs[idx];
                    let owned = build_fn();
                    let bytes = owned.to_compressed_bytes();
                    let path = out.join(format!("precompiled_{name}.ir2"));
                    fs::write(&path, bytes)
                        .unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
                    let ft_bytes = ironoak_grammar::OwnedFastTables::build_comb_blob(owned)
                        .unwrap_or_else(|| panic!("build fast tables for {name}"));
                    let ft_path = out.join(format!("precompiled_{name}.ft2"));
                    fs::write(&ft_path, ft_bytes)
                        .unwrap_or_else(|e| panic!("write {}: {e}", ft_path.display()));
                }
            });
        }
    });
}

fn find_tool(candidates: &[&str], extra_paths: &[&str]) -> Option<String> {
    if let Some(path) = env::var_os("PATH") {
        let dirs: Vec<PathBuf> = env::split_paths(&path).collect();
        for candidate in candidates {
            for dir in &dirs {
                if dir.join(candidate).is_file() {
                    return Some((*candidate).into());
                }
            }
        }
    }
    for extra in extra_paths {
        if PathBuf::from(extra).is_file() {
            return Some((*extra).into());
        }
    }
    None
}
