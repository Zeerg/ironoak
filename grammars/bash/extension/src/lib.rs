//! Loadable Bash grammar entry point. Parsing remains in the assembly runtime.

#[unsafe(no_mangle)]
pub extern "C" fn asast_grammar_v2() -> *const asast_abi::ModeGrammar {
    asast_bash::mode_grammar()
}
