//! Loadable JSON grammar entry point. Parsing remains in the assembly runtime.

#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v1() -> *const ironoak_abi::Grammar {
    ironoak_json::grammar()
}
