#[unsafe(no_mangle)]
pub extern "C" fn asast_grammar_v1() -> *const asast_abi::Grammar {
    asast_rust::grammar()
}
