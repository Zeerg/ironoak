#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v5() -> *const ironoak_abi::PrefixGrammar {
    ironoak_typescript::tables()
        .as_prefix_abi()
        .map_or(std::ptr::null(), |grammar| grammar as *const _)
}
