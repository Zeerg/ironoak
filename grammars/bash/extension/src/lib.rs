//! Loadable Bash grammar entry point. Parsing remains in the assembly runtime.

#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v2() -> *const ironoak_abi::ModeGrammar {
    ironoak_bash::mode_grammar()
}
