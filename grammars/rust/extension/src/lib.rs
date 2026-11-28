#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v1() -> *const ironoak_abi::Grammar {
    ironoak_rust::grammar()
}
