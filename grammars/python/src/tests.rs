use super::{grammar, mode_grammar};

#[test]
fn grammar_tables_are_stable_and_have_layout_symbols() {
    let first = grammar();
    assert!(std::ptr::eq(first, grammar()));
    assert!(first.state_count > 0);
    assert!(first.symbol_count > first.terminal_count);
    let modes = mode_grammar();
    assert!(std::ptr::eq(modes, mode_grammar()));
    assert!(modes.mode_count >= 3);
    assert_eq!(first.state_count, modes.common.state_count);
}
