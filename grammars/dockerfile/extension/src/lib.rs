#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v2() -> *const ironoak_abi::ModeGrammar {
    ironoak_dockerfile::mode_grammar()
}
