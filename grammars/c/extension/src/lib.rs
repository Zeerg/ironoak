#[unsafe(no_mangle)]
pub extern "C" fn asast_grammar_v3() -> *const asast_abi::ContextGrammar {
    asast_c::context_grammar()
}

#[unsafe(no_mangle)]
pub extern "C" fn asast_grammar_v4() -> *const asast_abi::AmbiguityGrammar {
    asast_c::tables()
        .as_ambiguity_abi()
        .map_or(std::ptr::null(), |grammar| grammar as *const _)
}
