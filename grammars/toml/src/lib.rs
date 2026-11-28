//! TOML 1.0 syntax grammar for the table-driven assembly parser.

use std::sync::OnceLock;

use ironoak_abi::{Grammar, MODE_POP, MODE_PUSH, MODE_SWITCH, ModeAction, ModeGrammar};
use ironoak_grammar::{GrammarBuilder, LexerMode, OwnedGrammar, Regex};

/// Returns immutable tables that remain valid for the life of the process.
pub fn grammar() -> &'static Grammar {
    &mode_grammar().common
}

/// Returns TOML's immutable context-sensitive lexer tables.
pub fn mode_grammar() -> &'static ModeGrammar {
    tables()
        .as_mode_abi()
        .expect("TOML grammar uses lexer modes")
}

/// Returns owned compiled TOML grammar tables.
pub fn tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(build)
}

fn build() -> OwnedGrammar {
    let mut g = GrammarBuilder::new();
    let token = |g: &mut GrammarBuilder, name: &str, regex: Regex| g.terminal(name, regex, false);
    let root_value_mode = g.lexer_mode("root_value");
    let array_value_mode = g.lexer_mode("array_value");
    let inline_key_mode = g.lexer_mode("inline_key");
    let inline_value_mode = g.lexer_mode("inline_value");

    let whitespace = g.skip("whitespace", Regex::bytes(b" \t").one_or_more());
    let comment = g.skip(
        "comment",
        Regex::sequence([Regex::byte(b'#'), toml_characters(b"\r\n").zero_or_more()]),
    );

    let eq = token(&mut g, "=", Regex::literal("="));
    let dot = token(&mut g, ".", Regex::literal("."));
    let comma = token(&mut g, ",", Regex::literal(","));
    let ls = token(&mut g, "[", Regex::literal("["));
    let rs = token(&mut g, "]", Regex::literal("]"));
    let lb = token(&mut g, "{", Regex::literal("{"));
    let rb = token(&mut g, "}", Regex::literal("}"));
    let aot_open = token(&mut g, "[[", Regex::literal("[["));
    let aot_close = token(&mut g, "]]", Regex::literal("]]"));
    let newline = token(
        &mut g,
        "newline",
        Regex::choice([Regex::literal("\n"), Regex::literal("\r\n")]),
    );

    let bare_key = g.terminal("bare_key", bare_key_pattern(), true);
    let quoted_key = g.terminal("quoted_key", quoted_key_pattern(), true);
    let boolean = g.terminal(
        "boolean",
        Regex::choice([Regex::literal("true"), Regex::literal("false")]),
        true,
    );
    let datetime = g.terminal("datetime", datetime_pattern(), true);
    let float = g.terminal("float", float_pattern(), true);
    let integer = g.terminal("integer", integer_pattern(), true);
    let string = g.terminal("string", string_pattern(), true);

    let key_modes = [LexerMode::DEFAULT, inline_key_mode];
    let value_modes = [root_value_mode, array_value_mode, inline_value_mode];
    g.set_token_modes(
        whitespace,
        &[
            LexerMode::DEFAULT,
            root_value_mode,
            array_value_mode,
            inline_key_mode,
            inline_value_mode,
        ],
    );
    g.set_token_modes(
        comment,
        &[LexerMode::DEFAULT, root_value_mode, array_value_mode],
    );
    g.set_token_modes(
        newline,
        &[LexerMode::DEFAULT, root_value_mode, array_value_mode],
    );
    g.set_token_modes(eq, &[LexerMode::DEFAULT, inline_key_mode]);
    g.set_token_modes(dot, &key_modes);
    g.set_token_modes(aot_open, &[LexerMode::DEFAULT]);
    g.set_token_modes(aot_close, &[LexerMode::DEFAULT]);
    g.set_token_modes(
        ls,
        &[
            LexerMode::DEFAULT,
            root_value_mode,
            array_value_mode,
            inline_value_mode,
        ],
    );
    g.set_token_modes(rs, &[LexerMode::DEFAULT, array_value_mode]);
    g.set_token_modes(lb, &value_modes);
    g.set_token_modes(rb, &[inline_key_mode, inline_value_mode]);
    g.set_token_modes(comma, &[array_value_mode, inline_value_mode]);
    g.set_token_modes(bare_key, &key_modes);
    g.set_token_modes(quoted_key, &key_modes);
    for terminal in [boolean, datetime, float, integer, string] {
        g.set_token_modes(terminal, &value_modes);
    }

    g.mode_action(
        LexerMode::DEFAULT,
        eq,
        ModeAction {
            operation: MODE_SWITCH,
            target: root_value_mode.id(),
        },
    );
    g.mode_action(
        inline_key_mode,
        eq,
        ModeAction {
            operation: MODE_SWITCH,
            target: inline_value_mode.id(),
        },
    );
    g.mode_action(
        root_value_mode,
        newline,
        ModeAction {
            operation: MODE_SWITCH,
            target: LexerMode::DEFAULT.id(),
        },
    );
    for mode in [root_value_mode, array_value_mode, inline_value_mode] {
        g.mode_action(
            mode,
            ls,
            ModeAction {
                operation: MODE_PUSH,
                target: array_value_mode.id(),
            },
        );
        g.mode_action(
            mode,
            lb,
            ModeAction {
                operation: MODE_PUSH,
                target: inline_key_mode.id(),
            },
        );
    }
    g.mode_action(
        array_value_mode,
        rs,
        ModeAction {
            operation: MODE_POP,
            target: 0,
        },
    );
    g.mode_action(
        inline_value_mode,
        comma,
        ModeAction {
            operation: MODE_SWITCH,
            target: inline_key_mode.id(),
        },
    );
    for mode in [inline_key_mode, inline_value_mode] {
        g.mode_action(
            mode,
            rb,
            ModeAction {
                operation: MODE_POP,
                target: 0,
            },
        );
    }

    let doc = g.nonterminal("document", true);
    let items = g.nonterminal("items", false);
    let line = g.nonterminal("line", false);
    let item = g.nonterminal("item", false);
    let table = g.nonterminal("table", true);
    let array_table = g.nonterminal("array_of_tables", true);
    let pair = g.nonterminal("pair", true);
    let key = g.nonterminal("key", true);
    let value = g.nonterminal("value", false);
    let array = g.nonterminal("array", true);
    let array_items = g.nonterminal("array_items", false);
    let array_tail = g.nonterminal("array_tail", false);
    let newlines = g.nonterminal("newlines", false);
    let inline_table = g.nonterminal("inline_table", true);
    let inline_pairs = g.nonterminal("inline_pairs", false);

    g.production(doc, [items]);
    g.production(doc, [items, item]);
    g.production(items, []);
    g.production(items, [items, line]);
    g.production(line, [item, newline]);
    g.production(line, [newline]);
    for entry in [table, array_table, pair] {
        g.production(item, [entry]);
    }

    g.production(table, [ls, key, rs]);
    g.production(array_table, [aot_open, key, aot_close]);
    g.production(pair, [key, eq, value]);

    g.production(key, [bare_key]);
    g.production(key, [quoted_key]);
    g.production(key, [key, dot, bare_key]);
    g.production(key, [key, dot, quoted_key]);

    for v in [
        string,
        integer,
        float,
        boolean,
        datetime,
        array,
        inline_table,
    ] {
        g.production(value, [v]);
    }

    g.production(array, [ls, newlines, array_items, rs]);
    g.production(array_items, []);
    g.production(array_items, [value, newlines, array_tail]);
    g.production(array_tail, []);
    g.production(array_tail, [comma, newlines, array_items]);
    g.production(newlines, []);
    g.production(newlines, [newlines, newline]);

    g.production(inline_table, [lb, rb]);
    g.production(inline_table, [lb, inline_pairs, rb]);
    g.production(inline_pairs, [pair]);
    g.production(inline_pairs, [inline_pairs, comma, pair]);

    g.start(doc);
    g.compile().expect("valid TOML subset grammar")
}

fn bare_key_pattern() -> Regex {
    Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::range(b'0', b'9'),
        Regex::bytes(b"_-"),
    ])
    .one_or_more()
}

fn quoted_key_pattern() -> Regex {
    let escape = basic_escape_pattern();
    let basic = Regex::sequence([
        Regex::byte(b'"'),
        Regex::choice([escape, toml_characters(b"\"\\\r\n")]).zero_or_more(),
        Regex::byte(b'"'),
    ]);
    let literal = Regex::sequence([
        Regex::byte(b'\''),
        toml_characters(b"'\r\n").zero_or_more(),
        Regex::byte(b'\''),
    ]);
    Regex::choice([basic, literal])
}

fn basic_escape_pattern() -> Regex {
    let hex = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let non_surrogate_hex = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'c'),
        Regex::range(b'A', b'C'),
        Regex::range(b'e', b'f'),
        Regex::range(b'E', b'F'),
    ]);
    let scalar_4 = Regex::choice([
        Regex::sequence([non_surrogate_hex, hex.clone().repeat(3, Some(3))]),
        Regex::sequence([
            Regex::bytes(b"Dd"),
            Regex::range(b'0', b'7'),
            hex.clone().repeat(2, Some(2)),
        ]),
    ]);
    let scalar_8 = Regex::choice([
        Regex::sequence([Regex::literal("0000"), scalar_4.clone()]),
        Regex::sequence([
            Regex::literal("000"),
            Regex::choice([
                Regex::range(b'1', b'9'),
                Regex::range(b'a', b'f'),
                Regex::range(b'A', b'F'),
            ]),
            hex.clone().repeat(4, Some(4)),
        ]),
        Regex::sequence([Regex::literal("0010"), hex.repeat(4, Some(4))]),
    ]);
    Regex::sequence([
        Regex::byte(b'\\'),
        Regex::choice([
            Regex::bytes(b"btnfr\"\\"),
            Regex::sequence([Regex::byte(b'u'), scalar_4]),
            Regex::sequence([Regex::byte(b'U'), scalar_8]),
        ]),
    ])
}

fn integer_pattern() -> Regex {
    let sign = Regex::bytes(b"+-").optional();
    let digit = Regex::range(b'0', b'9');
    let dec_tail = Regex::choice([
        digit.clone(),
        Regex::sequence([Regex::byte(b'_'), digit.clone()]),
    ])
    .zero_or_more();
    let dec = Regex::sequence([
        sign,
        Regex::choice([
            Regex::byte(b'0'),
            Regex::sequence([Regex::range(b'1', b'9'), dec_tail]),
        ]),
    ]);
    let hex_digit = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let hex = Regex::sequence([Regex::literal("0x"), digits_with_underscores(hex_digit)]);
    let oct_digit = Regex::range(b'0', b'7');
    let oct = Regex::sequence([Regex::literal("0o"), digits_with_underscores(oct_digit)]);
    let bin_digit = Regex::bytes(b"01");
    let bin = Regex::sequence([Regex::literal("0b"), digits_with_underscores(bin_digit)]);
    Regex::choice([hex, oct, bin, dec])
}

fn float_pattern() -> Regex {
    let sign = Regex::bytes(b"+-").optional();
    let digit = Regex::range(b'0', b'9');
    let digits = digits_with_underscores(digit.clone());
    let int_tail = Regex::choice([
        digit.clone(),
        Regex::sequence([Regex::byte(b'_'), digit.clone()]),
    ])
    .zero_or_more();
    let int_part = Regex::choice([
        Regex::byte(b'0'),
        Regex::sequence([Regex::range(b'1', b'9'), int_tail]),
    ]);
    let exp = Regex::sequence([
        Regex::bytes(b"eE"),
        Regex::bytes(b"+-").optional(),
        digits.clone(),
    ]);
    let frac = Regex::sequence([
        sign.clone(),
        int_part.clone(),
        Regex::byte(b'.'),
        digits.clone(),
        exp.clone().optional(),
    ]);
    let sci = Regex::sequence([sign.clone(), int_part, exp]);
    let special = Regex::choice([
        Regex::sequence([sign.clone(), Regex::literal("inf")]),
        Regex::sequence([sign, Regex::literal("nan")]),
    ]);
    Regex::choice([frac, sci, special])
}

fn digits_with_underscores(digit: Regex) -> Regex {
    Regex::sequence([
        digit.clone(),
        Regex::choice([digit.clone(), Regex::sequence([Regex::byte(b'_'), digit])]).zero_or_more(),
    ])
}

fn datetime_pattern() -> Regex {
    let d = Regex::range(b'0', b'9');
    let two = |first: (u8, u8), second: (u8, u8)| {
        Regex::sequence([
            Regex::range(first.0, first.1),
            Regex::range(second.0, second.1),
        ])
    };
    let hour = Regex::choice([
        two((b'0', b'1'), (b'0', b'9')),
        two((b'2', b'2'), (b'0', b'3')),
    ]);
    let date = Regex::sequence([
        d.clone(),
        d.clone(),
        d.clone(),
        d.clone(),
        Regex::byte(b'-'),
        d.clone(),
        d.clone(),
        Regex::byte(b'-'),
        d.clone(),
        d.clone(),
    ]);
    let clock = Regex::sequence([
        hour.clone(),
        Regex::byte(b':'),
        two((b'0', b'5'), (b'0', b'9')),
        Regex::byte(b':'),
        two((b'0', b'5'), (b'0', b'9')),
        Regex::sequence([Regex::byte(b'.'), d.clone().one_or_more()]).optional(),
    ]);
    let time = Regex::sequence([
        Regex::bytes(b"Tt "),
        clock.clone(),
        Regex::choice([
            Regex::bytes(b"Zz"),
            Regex::sequence([
                Regex::bytes(b"+-"),
                hour.clone(),
                Regex::byte(b':'),
                two((b'0', b'5'), (b'0', b'9')),
            ]),
        ])
        .optional(),
    ]);
    Regex::choice([clock, Regex::sequence([date.clone(), time.optional()])])
}

fn string_pattern() -> Regex {
    let escape = basic_escape_pattern();
    let basic_content = Regex::choice([escape.clone(), toml_characters(b"\\\r\n\"")]);
    let basic = Regex::sequence([
        Regex::byte(b'"'),
        basic_content.clone().zero_or_more(),
        Regex::byte(b'"'),
    ]);
    let literal = Regex::sequence([
        Regex::byte(b'\''),
        toml_characters(b"\r\n'").zero_or_more(),
        Regex::byte(b'\''),
    ]);
    let escaped_newline = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::bytes(b" \t").zero_or_more(),
        Regex::choice([Regex::literal("\r\n"), Regex::byte(b'\n')]),
        Regex::bytes(b" \t\r\n").zero_or_more(),
    ]);
    let basic_multiline_char = toml_characters(b"\\\"");
    let basic_multiline_content = Regex::choice([
        escape.clone(),
        escaped_newline,
        basic_multiline_char.clone(),
        Regex::sequence([Regex::byte(b'\"'), basic_multiline_char.clone()]),
        Regex::sequence([Regex::literal("\"\""), basic_multiline_char.clone()]),
        Regex::sequence([Regex::byte(b'\"'), escape.clone()]),
        Regex::sequence([Regex::literal("\"\""), escape]),
    ]);
    let multiline_basic = Regex::sequence([
        Regex::literal("\"\"\""),
        basic_multiline_content.zero_or_more(),
        Regex::choice([
            Regex::literal("\"\"\""),
            Regex::literal("\"\"\"\""),
            Regex::literal("\"\"\"\"\""),
        ]),
    ]);
    let literal_multiline_char = toml_characters(b"'");
    let literal_multiline_content = Regex::choice([
        literal_multiline_char.clone(),
        Regex::sequence([Regex::byte(b'\''), literal_multiline_char.clone()]),
        Regex::sequence([Regex::literal("''"), literal_multiline_char]),
    ]);
    let multiline_literal = Regex::sequence([
        Regex::literal("'''"),
        literal_multiline_content.zero_or_more(),
        Regex::choice([
            Regex::literal("'''"),
            Regex::literal("''''"),
            Regex::literal("'''''"),
        ]),
    ]);
    Regex::choice([multiline_basic, multiline_literal, basic, literal])
}

fn toml_characters(excluded: &[u8]) -> Regex {
    Regex::Bytes(
        (0..=u8::MAX)
            .filter(|byte| {
                (matches!(*byte, b'\t' | b'\n' | b'\r')
                    || (32..=126).contains(byte)
                    || *byte >= 128)
                    && *byte != 127
                    && !excluded.contains(byte)
            })
            .map(|byte| (byte, byte))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grammar_is_stable() {
        let a = grammar() as *const _;
        assert_eq!(a, grammar() as *const _);
        let modes = mode_grammar() as *const _;
        assert_eq!(modes, mode_grammar() as *const _);
        assert!(mode_grammar().mode_count >= 5);
    }

    #[test]
    fn grammar_has_named_syntax_nodes() {
        let g = grammar();
        let names = (0..g.symbol_count as usize)
            .map(|i| unsafe {
                let s = *g.symbol_names.add(i);
                std::str::from_utf8(std::slice::from_raw_parts(s.data, s.len)).unwrap()
            })
            .collect::<Vec<_>>();
        for name in [
            "document",
            "table",
            "array_of_tables",
            "pair",
            "key",
            "array",
            "inline_table",
            "string",
            "integer",
            "float",
            "boolean",
            "datetime",
            "bare_key",
            "quoted_key",
        ] {
            let index = names.iter().position(|value| *value == name).unwrap();
            assert_ne!(
                unsafe { *g.symbol_flags.add(index) } & ironoak_abi::SYMBOL_NAMED,
                0,
                "unnamed {name}",
            );
        }
    }
}
