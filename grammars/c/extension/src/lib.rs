#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v3() -> *const ironoak_abi::ContextGrammar {
    ironoak_c::context_grammar()
}

#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v4() -> *const ironoak_abi::AmbiguityGrammar {
    ironoak_c::tables()
        .as_ambiguity_abi()
        .map_or(std::ptr::null(), |grammar| grammar as *const _)
}
