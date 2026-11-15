#[unsafe(no_mangle)]
pub extern "C" fn asast_grammar_v2() -> *const asast_abi::ModeGrammar {
    asast_python::mode_grammar()
}
