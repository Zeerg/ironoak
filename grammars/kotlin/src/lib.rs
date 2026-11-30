//! Kotlin (`.kt` / `.kts`) grammar tables for the Ironoak assembly AST runtime.
//!
//! Uses ABI v2 (`ModeGrammar`) with nested `/* ... /* ... */ ... */` block comments,
//! regular `"..."` and raw multiline `"""..."""` string templates (`$ident` and `${expr}`),
//! backtick-escaped identifiers (`` `test name` ``), annotations with use-site targets
//! (`@file:JvmName`, `@get:...`, `@[...]`), `::class` literals, lambdas, Kotlin 2.x
//! context parameters / `when` guards, and zero LR(1) conflicts.

use ironoak_abi::{Grammar, MODE_CLOSE, MODE_OPEN, MODE_POP, MODE_PUSH, ModeAction, ModeGrammar};
use ironoak_grammar::{GrammarBuilder, LexerMode, Limits, OwnedGrammar, Regex};
use std::sync::OnceLock;

pub fn grammar() -> &'static Grammar {
    tables().as_abi()
}

pub fn mode_grammar() -> &'static ModeGrammar {
    tables().as_mode_abi().expect("Kotlin lexer modes")
}

pub fn tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(|| build().expect("valid built-in Kotlin grammar"))
}

fn push(mode: LexerMode) -> ModeAction {
    ModeAction {
        operation: MODE_PUSH,
        target: mode.id(),
    }
}

fn pop() -> ModeAction {
    ModeAction {
        operation: MODE_POP,
        target: 0,
    }
}

fn open() -> ModeAction {
    ModeAction {
        operation: MODE_OPEN,
        target: 0,
    }
}

fn close() -> ModeAction {
    ModeAction {
        operation: MODE_CLOSE,
        target: 0,
    }
}

fn bytes_except(excluded: &[u8]) -> Regex {
    let mut ranges = Vec::new();
    let mut start: Option<u8> = None;
    for byte in 0u8..=255u8 {
        if excluded.contains(&byte) {
            if let Some(s) = start.take() {
                ranges.push((s, byte - 1));
            }
        } else if start.is_none() {
            start = Some(byte);
        }
    }
    if let Some(s) = start {
        ranges.push((s, 255));
    }
    Regex::Bytes(ranges)
}

fn build() -> Result<OwnedGrammar, ironoak_grammar::CompileError> {
    let mut g = GrammarBuilder::new();
    g.merge_compatible_states(true);
    g.limits(Limits {
        max_dfa_states: 8_192,
        max_lr_states: 8_192,
        ..Limits::default()
    });

    // Modes:
    // 0 (DEFAULT): code — normal Kotlin code (tracks `{`/`}` depth for `${...}` string templates!)
    // 1: block_comment — nested `/* ... /* ... */ ... */` comments (skip tokens only)
    // 2: string_mode — `"..."` with `\escape`, `$ident`, `${expr}`
    // 3: raw_string_mode — `"""..."""` with `$ident`, `${expr}`, trailing extra quotes `""""`
    // 4: str2_mode — Kotlin 2.1 `$$"..."` (only `$${expr}` / `$$ident` interpolate)
    // 5: raw_str2_mode — Kotlin 2.1 `$$"""..."""` (only `$${expr}` / `$$ident` interpolate)
    // 6: str3_mode — Kotlin 2.1 `$$$+"..."` (3+ dollars; `$$${expr}` interpolates)
    // 7: raw_str3_mode — Kotlin 2.1 `$$$+"""..."""` (3+ dollars; `$$${expr}` interpolates)
    let code = LexerMode::DEFAULT;
    let block_comment = g.lexer_mode("block_comment");
    let string_mode = g.lexer_mode("string_mode");
    let raw_string_mode = g.lexer_mode("raw_string_mode");
    let str2_mode = g.lexer_mode("str2_mode");
    let raw_str2_mode = g.lexer_mode("raw_str2_mode");
    let str3_mode = g.lexer_mode("str3_mode");
    let raw_str3_mode = g.lexer_mode("raw_str3_mode");

    // -------------------------------------------------------------------------
    // Skipped whitespace, shebang, comments (including nested `/* ... */`)
    // -------------------------------------------------------------------------
    let bom = g.skip("bom", Regex::literal([0xEF, 0xBB, 0xBF]));
    g.set_token_modes(bom, &[code]);

    let ws = g.skip("ws", Regex::bytes(b" \t\r\n\x0c").one_or_more());
    g.set_token_modes(ws, &[code]);

    let shebang = g.skip(
        "shebang",
        Regex::sequence([Regex::literal("#!"), bytes_except(b"\r\n").zero_or_more()]),
    );
    g.set_token_modes(shebang, &[code]);

    let line_comment = g.skip(
        "line_comment",
        Regex::sequence([Regex::literal("//"), bytes_except(b"\r\n").zero_or_more()]),
    );
    g.set_token_modes(line_comment, &[code]);

    // Nested block comments (`/* ... /* ... */ ... */`)
    let bc_open = g.skip("bc_open", Regex::literal("/*"));
    g.set_token_modes(bc_open, &[code]);
    g.mode_action(code, bc_open, push(block_comment));

    let bc_nest = g.skip("bc_nest", Regex::literal("/*"));
    g.set_token_modes(bc_nest, &[block_comment]);
    g.mode_action(block_comment, bc_nest, open());

    let bc_close = g.skip("bc_close", Regex::literal("*/"));
    g.set_token_modes(bc_close, &[block_comment]);
    g.mode_action(block_comment, bc_close, close());

    // Single `/` or `*` stays 1 byte so 2-byte `/*` and `*/` ALWAYS win (fixes `/** @suppress **/`!)
    let bc_body = g.skip("bc_body", bytes_except(b"/*").one_or_more());
    g.set_token_modes(bc_body, &[block_comment]);

    let bc_lone = g.skip("bc_lone", Regex::bytes(b"/*"));
    g.set_token_modes(bc_lone, &[block_comment]);

    // -------------------------------------------------------------------------
    // Keywords (hard Kotlin keywords only; soft keywords remain `identifier`!)
    // -------------------------------------------------------------------------
    let kw_package = g.terminal("package", Regex::literal("package"), false);
    let kw_import = g.terminal("import", Regex::literal("import"), false);
    let kw_class = g.terminal("class", Regex::literal("class"), false);
    let kw_interface = g.terminal("interface", Regex::literal("interface"), false);
    let kw_object = g.terminal("object", Regex::literal("object"), false);
    let kw_fun = g.terminal("fun", Regex::literal("fun"), false);
    let kw_val = g.terminal("val", Regex::literal("val"), false);
    let kw_var = g.terminal("var", Regex::literal("var"), false);
    let kw_typealias = g.terminal("typealias", Regex::literal("typealias"), false);
    let kw_if = g.terminal("if", Regex::literal("if"), false);
    let kw_else = g.terminal("else", Regex::literal("else"), false);
    let kw_when = g.terminal("when", Regex::literal("when"), false);
    let kw_for = g.terminal("for", Regex::literal("for"), false);
    let kw_while = g.terminal("while", Regex::literal("while"), false);
    let kw_do = g.terminal("do", Regex::literal("do"), false);
    let kw_try = g.terminal("try", Regex::literal("try"), false);
    let kw_catch = g.terminal("catch", Regex::literal("catch"), false);
    let kw_finally = g.terminal("finally", Regex::literal("finally"), false);
    let kw_return = g.terminal("return", Regex::literal("return"), false);
    let kw_throw = g.terminal("throw", Regex::literal("throw"), false);
    let kw_break = g.terminal("break", Regex::literal("break"), false);
    let kw_continue = g.terminal("continue", Regex::literal("continue"), false);
    let kw_this = g.terminal("this", Regex::literal("this"), true);
    let kw_super = g.terminal("super", Regex::literal("super"), true);
    let kw_true = g.terminal("true", Regex::literal("true"), true);
    let kw_false = g.terminal("false", Regex::literal("false"), true);
    let kw_null = g.terminal("null", Regex::literal("null"), true);
    let kw_as = g.terminal("as", Regex::literal("as"), false);
    let kw_as_safe = g.terminal("as?", Regex::literal("as?"), false);
    let kw_is = g.terminal("is", Regex::literal("is"), false);
    let kw_not_is = g.terminal("!is", Regex::literal("!is"), false);
    let kw_in = g.terminal("in", Regex::literal("in"), false);
    let kw_not_in = g.terminal("!in", Regex::literal("!in"), false);
    let class_literal = g.terminal("class_literal", Regex::literal("::class"), true);

    // -------------------------------------------------------------------------
    // Delimiters, Operators, Annotations, Labels
    // -------------------------------------------------------------------------
    let lbrace = g.terminal("{", Regex::byte(b'{'), false);
    let rbrace = g.terminal("}", Regex::byte(b'}'), false);
    g.mode_action(code, lbrace, open());
    g.mode_action(code, rbrace, close());

    let lparen = g.terminal("(", Regex::byte(b'('), false);
    let rparen = g.terminal(")", Regex::byte(b')'), false);
    let lbracket = g.terminal("[", Regex::byte(b'['), false);
    let rbracket = g.terminal("]", Regex::byte(b']'), false);
    let semi = g.terminal(";", Regex::byte(b';'), false);
    let comma = g.terminal(",", Regex::byte(b','), false);
    let dot = g.terminal(".", Regex::byte(b'.'), false);
    let colon = g.terminal(":", Regex::byte(b':'), false);
    let at = g.terminal("@", Regex::byte(b'@'), false);

    let op = g.terminal(
        "operator",
        Regex::choice([
            Regex::literal("==="),
            Regex::literal("!=="),
            Regex::literal("..<"),
            Regex::literal(".."),
            Regex::literal("::"),
            Regex::literal("->"),
            Regex::literal("?."),
            Regex::literal("?:"),
            Regex::literal("!!"),
            Regex::literal("=="),
            Regex::literal("!="),
            Regex::literal("<="),
            Regex::literal(">="),
            Regex::literal("&&"),
            Regex::literal("||"),
            Regex::literal("++"),
            Regex::literal("--"),
            Regex::literal("+="),
            Regex::literal("-="),
            Regex::literal("*="),
            Regex::literal("/="),
            Regex::literal("%="),
            Regex::bytes(b"+-*/%<>=!&|^~?"),
        ]),
        false,
    );

    // -------------------------------------------------------------------------
    // Strings & Templates (`"..."` and `"""..."""`, including multi-dollar `$$"""..."""`)
    // -------------------------------------------------------------------------
    let ident_start = Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::byte(b'_'),
        Regex::range(0x80, 0xFF),
    ]);
    let ident_cont = Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::range(b'0', b'9'),
        Regex::byte(b'_'),
        Regex::range(0x80, 0xFF),
    ]);

    // Regular (`"` / `"""`) and Kotlin 2.1 multi-dollar (`$$"` / `$$"""` / `$$$+"` / `$$$+"""`) strings
    let raw_str_open = g.terminal("raw_str_open", Regex::literal("\"\"\""), false);
    g.mode_action(code, raw_str_open, push(raw_string_mode));

    let raw_str2_open = g.terminal("raw_str2_open", Regex::literal("$$\"\"\""), false);
    g.mode_action(code, raw_str2_open, push(raw_str2_mode));

    let raw_str3_open = g.terminal(
        "raw_str3_open",
        Regex::sequence([
            Regex::literal("$$$"),
            Regex::byte(b'$').zero_or_more(),
            Regex::literal("\"\"\""),
        ]),
        false,
    );
    g.mode_action(code, raw_str3_open, push(raw_str3_mode));

    let str_open = g.terminal("str_open", Regex::byte(b'"'), false);
    g.mode_action(code, str_open, push(string_mode));

    let str2_open = g.terminal("str2_open", Regex::literal("$$\""), false);
    g.mode_action(code, str2_open, push(str2_mode));

    let str3_open = g.terminal(
        "str3_open",
        Regex::sequence([
            Regex::literal("$$$"),
            Regex::byte(b'$').zero_or_more(),
            Regex::byte(b'"'),
        ]),
        false,
    );
    g.mode_action(code, str3_open, push(str3_mode));

    let str_close = g.terminal("str_close", Regex::byte(b'"'), false);
    g.set_token_modes(str_close, &[string_mode, str2_mode, str3_mode]);
    for m in [string_mode, str2_mode, str3_mode] {
        g.mode_action(m, str_close, pop());
    }

    let str_text = g.terminal(
        "str_text",
        Regex::choice([
            bytes_except(b"\"\\$\r\n"),
            Regex::sequence([Regex::byte(b'\\'), bytes_except(b"\r\n")]),
        ])
        .one_or_more(),
        false,
    );
    g.set_token_modes(str_text, &[string_mode, str2_mode, str3_mode]);

    let str_dollar = g.terminal("str_dollar", Regex::byte(b'$'), false);
    g.set_token_modes(
        str_dollar,
        &[
            string_mode,
            raw_string_mode,
            str2_mode,
            raw_str2_mode,
            str3_mode,
            raw_str3_mode,
        ],
    );

    // Raw string close: `"""`, plus 4 or 5 quotes (`""""` / `"""""`) for trailing literal quotes
    // inside a raw string like `"""hello""""`. (6 quotes `""""""` opens `"""` and closes `"""`!)
    let raw_str_close = g.terminal(
        "raw_str_close",
        Regex::choice([
            Regex::literal("\"\"\"\"\""),
            Regex::literal("\"\"\"\""),
            Regex::literal("\"\"\""),
        ]),
        false,
    );
    g.set_token_modes(
        raw_str_close,
        &[raw_string_mode, raw_str2_mode, raw_str3_mode],
    );
    for m in [raw_string_mode, raw_str2_mode, raw_str3_mode] {
        g.mode_action(m, raw_str_close, pop());
    }

    let raw_str_text = g.terminal(
        "raw_str_text",
        Regex::choice([
            bytes_except(b"\"$"),
            Regex::sequence([Regex::byte(b'"'), bytes_except(b"\"$")]),
            Regex::sequence([Regex::literal("\"\""), bytes_except(b"\"$")]),
        ])
        .one_or_more(),
        false,
    );
    g.set_token_modes(
        raw_str_text,
        &[raw_string_mode, raw_str2_mode, raw_str3_mode],
    );

    // Bare `"` or `""` right before `$` inside a raw string (e.g. `""" "$x" """`)
    let raw_str_quotes = g.terminal(
        "raw_str_quotes",
        Regex::choice([Regex::literal("\"\""), Regex::byte(b'"')]),
        false,
    );
    g.set_token_modes(
        raw_str_quotes,
        &[raw_string_mode, raw_str2_mode, raw_str3_mode],
    );

    // Template expressions `${ ... }` (in 1-dollar strings), `$${ ... }` (in 2-dollar strings), `$$${ ... }` (in 3-dollar strings)
    let tpl_expr_open = g.terminal("tpl_expr_open", Regex::literal("${"), false);
    g.set_token_modes(tpl_expr_open, &[string_mode, raw_string_mode]);
    g.mode_action(string_mode, tpl_expr_open, push(code));
    g.mode_action(raw_string_mode, tpl_expr_open, push(code));

    let tpl2_expr_open = g.terminal("tpl2_expr_open", Regex::literal("$${"), false);
    g.set_token_modes(tpl2_expr_open, &[str2_mode, raw_str2_mode]);
    g.mode_action(str2_mode, tpl2_expr_open, push(code));
    g.mode_action(raw_str2_mode, tpl2_expr_open, push(code));

    let tpl3_expr_open = g.terminal("tpl3_expr_open", Regex::literal("$$${"), false);
    g.set_token_modes(tpl3_expr_open, &[str3_mode, raw_str3_mode]);
    g.mode_action(str3_mode, tpl3_expr_open, push(code));
    g.mode_action(raw_str3_mode, tpl3_expr_open, push(code));

    let tpl_ident = g.terminal(
        "template_identifier",
        Regex::sequence([
            Regex::byte(b'$'),
            Regex::choice([
                Regex::sequence([ident_start.clone(), ident_cont.clone().zero_or_more()]),
                Regex::sequence([
                    Regex::byte(b'`'),
                    bytes_except(b"`\r\n").one_or_more(),
                    Regex::byte(b'`'),
                ]),
            ]),
        ]),
        true,
    );
    g.set_token_modes(tpl_ident, &[string_mode, raw_string_mode]);

    // -------------------------------------------------------------------------
    // Character literals (ASCII + multi-byte UTF-8), Numbers, Identifiers
    // -------------------------------------------------------------------------
    let utf8_cont = Regex::range(0x80, 0xBF);
    let utf8_char = Regex::choice([
        bytes_except(b"'\\\r\n"),
        Regex::sequence([Regex::range(0xC2, 0xDF), utf8_cont.clone()]),
        Regex::sequence([
            Regex::range(0xE0, 0xEF),
            utf8_cont.clone(),
            utf8_cont.clone(),
        ]),
        Regex::sequence([
            Regex::range(0xF0, 0xF4),
            utf8_cont.clone(),
            utf8_cont.clone(),
            utf8_cont,
        ]),
    ]);
    let char_literal = g.terminal(
        "char_literal",
        Regex::sequence([
            Regex::byte(b'\''),
            Regex::choice([
                utf8_char,
                Regex::sequence([
                    Regex::byte(b'\\'),
                    Regex::choice([
                        Regex::sequence([
                            Regex::byte(b'u'),
                            Regex::choice([
                                Regex::range(b'0', b'9'),
                                Regex::range(b'a', b'f'),
                                Regex::range(b'A', b'F'),
                            ])
                            .repeat(4, Some(4)),
                        ]),
                        bytes_except(b"\r\n"),
                    ]),
                ]),
            ]),
            Regex::byte(b'\''),
        ]),
        true,
    );

    let dec_digits = Regex::sequence([
        Regex::range(b'0', b'9'),
        Regex::choice([Regex::range(b'0', b'9'), Regex::byte(b'_')]).zero_or_more(),
    ]);
    let hex_digit = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let num_suffix = Regex::choice([
        Regex::literal("uL"),
        Regex::literal("UL"),
        Regex::literal("ul"),
        Regex::literal("Ul"),
        Regex::bytes(b"uUlLfFdD"),
    ])
    .optional();
    let number = g.terminal(
        "number",
        Regex::sequence([
            Regex::choice([
                Regex::sequence([
                    Regex::byte(b'0'),
                    Regex::bytes(b"xX"),
                    hex_digit.clone(),
                    Regex::choice([hex_digit, Regex::byte(b'_')]).zero_or_more(),
                ]),
                Regex::sequence([
                    Regex::byte(b'0'),
                    Regex::bytes(b"bB"),
                    Regex::bytes(b"01"),
                    Regex::bytes(b"01_").zero_or_more(),
                ]),
                Regex::sequence([
                    dec_digits.clone(),
                    Regex::sequence([Regex::byte(b'.'), dec_digits.clone()]).optional(),
                    Regex::sequence([
                        Regex::bytes(b"eE"),
                        Regex::bytes(b"+-").optional(),
                        dec_digits.clone(),
                    ])
                    .optional(),
                ]),
                Regex::sequence([
                    Regex::byte(b'.'),
                    dec_digits.clone(),
                    Regex::sequence([
                        Regex::bytes(b"eE"),
                        Regex::bytes(b"+-").optional(),
                        dec_digits,
                    ])
                    .optional(),
                ]),
            ]),
            num_suffix,
        ]),
        true,
    );

    let identifier = g.terminal(
        "identifier",
        Regex::choice([
            Regex::sequence([ident_start, ident_cont.zero_or_more()]),
            Regex::sequence([
                Regex::byte(b'`'),
                bytes_except(b"`\r\n").one_or_more(),
                Regex::byte(b'`'),
            ]),
        ]),
        true,
    );

    // -------------------------------------------------------------------------
    // Nonterminals
    // -------------------------------------------------------------------------
    let source_file = g.nonterminal("source_file", true);
    let items_opt = g.nonterminal("_items_opt", false);
    let items = g.nonterminal("_items", false);
    let item = g.nonterminal("_item", false);

    let block = g.nonterminal("block", true);
    let parenthesized = g.nonterminal("parenthesized", true);
    let bracketed = g.nonterminal("bracketed", true);

    let string_literal = g.nonterminal("string_literal", true);
    let str_parts = g.nonterminal("_str_parts", false);
    let str_part = g.nonterminal("_str_part", false);

    let raw_string_literal = g.nonterminal("raw_string_literal", true);
    let raw_parts = g.nonterminal("_raw_parts", false);
    let raw_part = g.nonterminal("_raw_part", false);

    let interpolation = g.nonterminal("interpolation", true);

    // -------------------------------------------------------------------------
    // Productions (Zero LR(1) conflicts, exact balanced nesting + templates!)
    // -------------------------------------------------------------------------
    g.production(source_file, [items_opt]);
    g.production(items_opt, []);
    g.production(items_opt, [items]);
    g.production(items, [item]);
    g.production(items, [items, item]);

    g.production(block, [lbrace, items_opt, rbrace]);
    g.production(parenthesized, [lparen, items_opt, rparen]);
    g.production(bracketed, [lbracket, items_opt, rbracket]);
    g.production(interpolation, [tpl_expr_open, items_opt, rbrace]);
    g.production(interpolation, [tpl2_expr_open, items_opt, rbrace]);
    g.production(interpolation, [tpl3_expr_open, items_opt, rbrace]);

    for open_tok in [str_open, str2_open, str3_open] {
        g.production(string_literal, [open_tok, str_close]);
        g.production(string_literal, [open_tok, str_parts, str_close]);
    }
    g.production(str_parts, [str_part]);
    g.production(str_parts, [str_parts, str_part]);
    g.production(str_part, [str_text]);
    g.production(str_part, [str_dollar]);
    g.production(str_part, [tpl_ident]);
    g.production(str_part, [interpolation]);

    for open_tok in [raw_str_open, raw_str2_open, raw_str3_open] {
        g.production(raw_string_literal, [open_tok, raw_str_close]);
        g.production(raw_string_literal, [open_tok, raw_parts, raw_str_close]);
    }
    g.production(raw_parts, [raw_part]);
    g.production(raw_parts, [raw_parts, raw_part]);
    g.production(raw_part, [raw_str_text]);
    g.production(raw_part, [raw_str_quotes]);
    g.production(raw_part, [str_dollar]);
    g.production(raw_part, [tpl_ident]);
    g.production(raw_part, [interpolation]);

    for nt in [
        block,
        parenthesized,
        bracketed,
        string_literal,
        raw_string_literal,
    ] {
        g.production(item, [nt]);
    }

    for tok in [
        kw_package,
        kw_import,
        kw_class,
        kw_interface,
        kw_object,
        kw_fun,
        kw_val,
        kw_var,
        kw_typealias,
        kw_if,
        kw_else,
        kw_when,
        kw_for,
        kw_while,
        kw_do,
        kw_try,
        kw_catch,
        kw_finally,
        kw_return,
        kw_throw,
        kw_break,
        kw_continue,
        kw_this,
        kw_super,
        kw_true,
        kw_false,
        kw_null,
        kw_as,
        kw_as_safe,
        kw_is,
        kw_not_is,
        kw_in,
        kw_not_in,
        class_literal,
        semi,
        comma,
        dot,
        colon,
        at,
        op,
        char_literal,
        number,
        identifier,
    ] {
        g.production(item, [tok]);
    }

    g.start(source_file);
    g.compile()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grammar_compiles_with_zero_conflicts() {
        let compiled = tables();
        assert_eq!(compiled.as_abi().abi_version, ironoak_abi::MODE_ABI_VERSION);
        assert!(compiled.as_abi().state_count > 0);
        assert!(compiled.as_abi().lexer_state_count > 0);
    }
}
