#[unsafe(no_mangle)]
pub extern "C" fn asast_grammar_v2() -> *const asast_abi::ModeGrammar {
    asast_go::mode_grammar()
}

#[unsafe(no_mangle)]
pub extern "C" fn asast_grammar_v4() -> *const asast_abi::AmbiguityGrammar {
    asast_go::tables()
        .as_ambiguity_abi()
        .expect("Go grammar emits ABI4 ambiguity tables")
}
