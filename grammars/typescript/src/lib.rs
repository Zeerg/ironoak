//! A semicolon-required TypeScript syntax subset for the shared LR runtime.
//!
//! ASCII regex literals use isolated lexer modes after selected operand punctuation and root-level `return`.
//! Anchored `/^.../` literals also keep their existing routes. JSX and automatic semicolon insertion remain unsupported.

use std::sync::OnceLock;

use asast_abi::{
    Grammar, MODE_CLOSE, MODE_ENTER, MODE_OPEN, MODE_POP, MODE_PUSH, MODE_SWITCH, ModeAction,
    ModeGrammar,
};
use asast_grammar::{GrammarBuilder, LexerMode, Limits, OwnedGrammar, Regex};

/// Returns immutable grammar tables that remain valid for the life of the process.
pub fn grammar() -> &'static Grammar {
    tables().as_abi()
}

/// Returns the mode descriptor for nested templates and ASCII regular-expression literals.
pub fn mode_grammar() -> &'static ModeGrammar {
    tables().as_mode_abi().expect("TypeScript lexer modes")
}

/// Returns the strict JavaScript grammar tables for the shared LR runtime.
/// This grammar has no TypeScript annotations, declarations, or assertions.
pub fn javascript_grammar() -> &'static Grammar {
    javascript_tables().as_abi()
}

/// Returns the process-lifetime lexer-mode descriptor for JavaScript.
pub fn javascript_mode_grammar() -> &'static ModeGrammar {
    javascript_tables()
        .as_mode_abi()
        .expect("JavaScript lexer mode")
}

/// Returns the process-lifetime TypeScript grammar and lexer tables.
pub fn tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(|| build_with_dialect(true))
}

/// Returns the process-lifetime strict JavaScript grammar and lexer tables.
pub fn javascript_tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(|| build_with_dialect(false))
}

fn build_with_dialect(typescript: bool) -> OwnedGrammar {
    let mut g = GrammarBuilder::new();
    // Canonical expression contexts need larger state, item, and table budgets.
    g.limits(Limits {
        max_lr_states: if typescript { 65_536 } else { 131_072 },
        max_lr_items: if typescript { 24_000_000 } else { 48_000_000 },
        max_table_entries: if typescript { 33_554_432 } else { 67_108_864 },
        ..Limits::default()
    });
    let kw = |g: &mut GrammarBuilder, s: &str| g.terminal(s, Regex::literal(s), false);
    let op = |g: &mut GrammarBuilder, s: &str| g.terminal(s, Regex::literal(s), false);
    let (
        klet,
        kconst,
        kvar,
        kfunction,
        kreturn,
        kif,
        kelse,
        kwhile,
        kfor,
        kof,
        kexport,
        kinterface,
        ktype,
        ktrue,
        kfalse,
        knull,
        knew,
        kclass,
        kasync,
        kawait,
    ) = (
        kw(&mut g, "let"),
        kw(&mut g, "const"),
        kw(&mut g, "var"),
        kw(&mut g, "function"),
        kw(&mut g, "return"),
        kw(&mut g, "if"),
        kw(&mut g, "else"),
        kw(&mut g, "while"),
        kw(&mut g, "for"),
        kw(&mut g, "of"),
        kw(&mut g, "export"),
        kw(&mut g, "interface"),
        g.terminal("type_keyword", Regex::literal("type"), false),
        kw(&mut g, "true"),
        kw(&mut g, "false"),
        kw(&mut g, "null"),
        kw(&mut g, "new"),
        kw(&mut g, "class"),
        kw(&mut g, "async"),
        kw(&mut g, "await"),
    );
    let (kimport, kfrom, as_token, kmeta) = (
        kw(&mut g, "import"),
        kw(&mut g, "from"),
        kw(&mut g, "as"),
        kw(&mut g, "meta"),
    );
    let kthrow = kw(&mut g, "throw");
    let (ktry, kcatch, kfinally) = (
        kw(&mut g, "try"),
        kw(&mut g, "catch"),
        kw(&mut g, "finally"),
    );
    let ktypeof = kw(&mut g, "typeof");
    let kvoid = kw(&mut g, "void");
    let kdelete = kw(&mut g, "delete");
    let (kswitch, kcase, kdefault, kbreak) = (
        kw(&mut g, "switch"),
        kw(&mut g, "case"),
        kw(&mut g, "default"),
        kw(&mut g, "break"),
    );
    let kkeyof = kw(&mut g, "keyof");
    let kis = kw(&mut g, "is");
    let kin = kw(&mut g, "in");
    let kinstanceof = kw(&mut g, "instanceof");
    let kenum = kw(&mut g, "enum");
    let kdeclare = kw(&mut g, "declare");
    let kget = kw(&mut g, "get");
    let kset = kw(&mut g, "set");
    let koverride = kw(&mut g, "override");
    let coalesce = op(&mut g, "??");
    let nullish_assign = op(&mut g, "??=");
    let (or_assign, and_assign) = (op(&mut g, "||="), op(&mut g, "&&="));
    let (plus_assign, minus_assign, multiply_assign, divide_assign, remainder_assign) = (
        op(&mut g, "+="),
        op(&mut g, "-="),
        op(&mut g, "*="),
        op(&mut g, "/="),
        op(&mut g, "%="),
    );
    let (kextends, kimplements, kpublic, kprivate, kprotected, kstatic, kabstract, kreadonly) = (
        kw(&mut g, "extends"),
        kw(&mut g, "implements"),
        kw(&mut g, "public"),
        kw(&mut g, "private"),
        kw(&mut g, "protected"),
        kw(&mut g, "static"),
        kw(&mut g, "abstract"),
        kw(&mut g, "readonly"),
    );
    let (semi, colon, comma, dot, qdot, assign, arrow, lp, rp, lb, rb, ls, rs, question) = (
        op(&mut g, ";"),
        op(&mut g, ":"),
        op(&mut g, ","),
        op(&mut g, "."),
        op(&mut g, "?."),
        op(&mut g, "="),
        op(&mut g, "=>"),
        op(&mut g, "("),
        op(&mut g, ")"),
        op(&mut g, "{"),
        op(&mut g, "}"),
        op(&mut g, "["),
        op(&mut g, "]"),
        op(&mut g, "?"),
    );
    let type_union = op(&mut g, "|");
    let type_intersection = op(&mut g, "&");
    let decorator_mark = op(&mut g, "@");
    let (
        plus,
        minus,
        star,
        slash,
        percent,
        eq,
        neq,
        strict_eq,
        strict_neq,
        lt,
        lte,
        gt,
        gte,
        and,
        or,
        not,
        inc,
        dec,
    ) = (
        op(&mut g, "+"),
        op(&mut g, "-"),
        op(&mut g, "*"),
        op(&mut g, "/"),
        op(&mut g, "%"),
        op(&mut g, "=="),
        op(&mut g, "!="),
        op(&mut g, "==="),
        op(&mut g, "!=="),
        op(&mut g, "<"),
        op(&mut g, "<="),
        op(&mut g, ">"),
        op(&mut g, ">="),
        op(&mut g, "&&"),
        op(&mut g, "||"),
        op(&mut g, "!"),
        op(&mut g, "++"),
        op(&mut g, "--"),
    );
    let asserts_token = g.terminal("asserts_token", Regex::literal("asserts"), true);
    let satisfies_token = g.terminal("satisfies_token", Regex::literal("satisfies"), true);
    let assertion_parameter_token = g.terminal("assertion_parameter_token", identifier(), true);
    g.set_token_modes(assertion_parameter_token, &[]);
    let infer_token = g.terminal("infer_token", Regex::literal("infer"), true);
    let identifier_token = g.terminal("identifier_token", identifier(), true);
    let identifier = g.nonterminal("identifier", false);
    let identifier_name = g.nonterminal("identifier_name", false);
    let property_name = g.nonterminal("property_name", false);
    let hex_digit = Regex::Bytes(vec![(b'0', b'9'), (b'A', b'F'), (b'a', b'f')]);
    let decimal_mantissa = Regex::sequence([
        Regex::sequence([
            Regex::range(b'0', b'9'),
            Regex::choice([
                Regex::range(b'0', b'9'),
                Regex::sequence([Regex::byte(b'_'), Regex::range(b'0', b'9')]),
            ])
            .zero_or_more(),
        ]),
        Regex::sequence([Regex::byte(b'.'), Regex::range(b'0', b'9').one_or_more()]).optional(),
    ]);
    let number = g.terminal(
        "number",
        Regex::choice([
            Regex::sequence([
                decimal_mantissa.clone(),
                Regex::sequence([
                    Regex::bytes(b"eE"),
                    Regex::bytes(b"+-").optional(),
                    Regex::range(b'0', b'9'),
                    Regex::choice([
                        Regex::range(b'0', b'9'),
                        Regex::sequence([Regex::byte(b'_'), Regex::range(b'0', b'9')]),
                    ])
                    .zero_or_more(),
                ])
                .optional(),
            ]),
            Regex::sequence([
                Regex::byte(b'0'),
                Regex::bytes(b"xX"),
                hex_digit.clone(),
                Regex::choice([
                    hex_digit.clone(),
                    Regex::sequence([Regex::byte(b'_'), hex_digit]),
                ])
                .zero_or_more(),
            ]),
            Regex::sequence([
                Regex::byte(b'0'),
                Regex::bytes(b"bB"),
                Regex::range(b'0', b'1'),
                Regex::choice([
                    Regex::range(b'0', b'1'),
                    Regex::sequence([Regex::byte(b'_'), Regex::range(b'0', b'1')]),
                ])
                .zero_or_more(),
            ]),
            Regex::sequence([
                Regex::byte(b'0'),
                Regex::bytes(b"oO"),
                Regex::range(b'0', b'7'),
                Regex::choice([
                    Regex::range(b'0', b'7'),
                    Regex::sequence([Regex::byte(b'_'), Regex::range(b'0', b'7')]),
                ])
                .zero_or_more(),
            ]),
        ]),
        true,
    );
    // The earlier number token wins valid ties. Longer invalid suffixes cannot split into identifiers.
    g.terminal(
        "invalid_hex_number",
        Regex::sequence([
            Regex::byte(b'0'),
            Regex::bytes(b"xX"),
            Regex::Bytes(vec![
                (b'$', b'$'),
                (b'0', b'9'),
                (b'A', b'Z'),
                (b'_', b'_'),
                (b'a', b'z'),
            ])
            .zero_or_more(),
        ]),
        false,
    );
    g.terminal(
        "invalid_binary_or_octal_number",
        Regex::sequence([
            Regex::byte(b'0'),
            Regex::bytes(b"bBoO"),
            Regex::Bytes(vec![
                (b'$', b'$'),
                (b'0', b'9'),
                (b'A', b'Z'),
                (b'_', b'_'),
                (b'a', b'z'),
            ])
            .zero_or_more(),
        ]),
        false,
    );
    // Require an exponent marker. Do not consume old decimal property-access boundaries.
    g.terminal(
        "invalid_decimal_exponent",
        Regex::sequence([
            decimal_mantissa,
            Regex::bytes(b"eE"),
            Regex::bytes(b"+-").optional(),
            Regex::Bytes(vec![
                (b'$', b'$'),
                (b'0', b'9'),
                (b'A', b'Z'),
                (b'_', b'_'),
                (b'a', b'z'),
            ])
            .zero_or_more(),
        ]),
        false,
    );
    let string = g.terminal("string", Regex::choice([quoted(b'\''), quoted(b'"')]), true);
    let template_quote = op(&mut g, "`");
    let template_open = op(&mut g, "${");
    let template_text = g.terminal("template_text", not_bytes(b"`$\\").one_or_more(), true);
    let template_dollar = g.terminal("template_dollar", Regex::byte(b'$'), true);
    let template_escape = g.terminal(
        "template_escape",
        Regex::sequence([Regex::byte(b'\\'), Regex::Bytes(vec![(0, 255)])]),
        true,
    );
    let regex_start = g.terminal("regular_expression_start", Regex::literal("/^"), false);
    let general_regex_start =
        g.terminal("general_regular_expression_start", Regex::byte(b'/'), false);
    // New terminals start in DEFAULT. Exclude this opener before copying any mode.
    g.set_token_modes(general_regex_start, &[]);
    // ASCII payloads exclude CR and LF. Non-ASCII line separators remain unsupported.
    let regex_text_bytes = Regex::Bytes(vec![(0, 9), (11, 12), (14, 46), (48, 90), (93, 127)]);
    let regex_text = g.terminal(
        "regular_expression_text",
        regex_text_bytes.clone().one_or_more(),
        true,
    );
    // A leading '*' belongs to a comment opener, even if that comment is incomplete.
    let regex_initial_text = g.terminal(
        "regular_expression_initial_text",
        Regex::sequence([
            Regex::Bytes(vec![
                (0, 9),
                (11, 12),
                (14, 41),
                (43, 46),
                (48, 90),
                (93, 127),
            ]),
            regex_text_bytes.zero_or_more(),
        ]),
        true,
    );
    g.set_token_modes(regex_initial_text, &[]);
    let regex_escaped_byte = Regex::Bytes(vec![(0, 9), (11, 12), (14, 127)]);
    let regex_escape_token = g.terminal(
        "regular_expression_escape_token",
        Regex::sequence([Regex::byte(b'\\'), regex_escaped_byte.clone()]),
        true,
    );
    let regex_class_start = g.terminal("regular_expression_class_start", Regex::byte(b'['), false);
    let regex_class_end = g.terminal("regular_expression_class_end", Regex::byte(b']'), false);
    let regex_class_text = g.terminal(
        "regular_expression_class_text",
        Regex::Bytes(vec![(0, 9), (11, 12), (14, 91), (94, 127)]).one_or_more(),
        true,
    );
    let regex_class_escape_token = g.terminal(
        "regular_expression_class_escape_token",
        Regex::sequence([Regex::byte(b'\\'), regex_escaped_byte]),
        true,
    );
    let regex_end = g.terminal(
        "regular_expression_end",
        Regex::sequence([
            Regex::byte(b'/'),
            Regex::choice([
                Regex::range(b'a', b'z'),
                Regex::range(b'A', b'Z'),
                Regex::range(b'0', b'9'),
                Regex::bytes(b"_$"),
            ])
            .zero_or_more(),
        ]),
        false,
    );
    let linebreak = Regex::choice([
        Regex::sequence([Regex::byte(b'\r'), Regex::byte(b'\n')]),
        Regex::byte(b'\r'),
        Regex::byte(b'\n'),
    ]);
    let whitespace = if typescript {
        Regex::choice([
            Regex::byte(b' '),
            Regex::byte(b'\t'),
            Regex::byte(b'\r'),
            Regex::byte(b'\n'),
        ])
    } else {
        Regex::choice([Regex::byte(b' '), Regex::byte(b'\t')])
    };
    let assertion_horizontal_space = g.skip(
        "assertion_horizontal_space",
        Regex::bytes(b" \t").one_or_more(),
    );
    g.set_token_modes(assertion_horizontal_space, &[]);
    let whitespace = g.skip("whitespace", whitespace.one_or_more());
    let line_comment = g.skip(
        "line_comment",
        Regex::sequence([Regex::literal("//"), not_bytes(b"\r\n").zero_or_more()]),
    );
    let assertion_block_comment = g.skip(
        "assertion_block_comment",
        Regex::sequence([
            Regex::literal("/*"),
            Regex::choice([
                Regex::Bytes(vec![(0, 9), (11, 12), (14, 41), (43, 127)]),
                Regex::sequence([
                    Regex::byte(b'*').one_or_more(),
                    Regex::Bytes(vec![(0, 9), (11, 12), (14, 41), (43, 46), (48, 127)]),
                ]),
            ])
            .zero_or_more(),
            Regex::byte(b'*').one_or_more(),
            Regex::byte(b'/'),
        ]),
    );
    g.set_token_modes(assertion_block_comment, &[]);
    let comment_star = Regex::byte(b'*');
    let comment_body = Regex::choice([
        not_bytes(b"*"),
        Regex::sequence([comment_star.clone().one_or_more(), not_bytes(b"*/")]),
    ])
    .zero_or_more();
    let block_comment = g.skip(
        "block_comment",
        Regex::sequence([
            Regex::literal("/*"),
            comment_body,
            comment_star.one_or_more(),
            Regex::byte(b'/'),
        ]),
    );
    let (line_terminator, semicolon_linebreak, plus_linebreak, linebreak_plus) = if typescript {
        (None, None, None, None)
    } else {
        let indent = Regex::Bytes(vec![(b' ', b' '), (b'\t', b'\t')]).zero_or_more();
        let repeated_linebreaks =
            Regex::sequence([indent.clone(), linebreak.clone()]).zero_or_more();
        let line_terminator =
            Regex::sequence([linebreak.clone(), repeated_linebreaks, indent.clone()]);
        (
            Some(g.terminal("line_terminator", line_terminator.clone(), false)),
            Some(g.terminal(
                "semicolon_linebreak",
                Regex::sequence([Regex::byte(b';'), line_terminator.clone()]),
                false,
            )),
            Some(g.terminal(
                "plus_linebreak",
                Regex::sequence([Regex::byte(b'+'), linebreak.clone(), indent.clone()]),
                false,
            )),
            Some(g.terminal(
                "linebreak_plus",
                Regex::sequence([linebreak, indent, Regex::byte(b'+')]),
                false,
            )),
        )
    };

    let template_mode = g.lexer_mode("template");
    let template_expression_mode = g.lexer_mode("template_expression");
    let regex_mode = g.lexer_mode("regular_expression");
    let regex_class_mode = g.lexer_mode("regular_expression_class");
    for token in [
        template_open,
        template_text,
        template_dollar,
        template_escape,
    ] {
        g.set_token_modes(token, &[template_mode]);
    }
    for token in [regex_text, regex_escape_token, regex_class_start, regex_end] {
        g.set_token_modes(token, &[regex_mode]);
    }
    for token in [regex_class_text, regex_class_escape_token, regex_class_end] {
        g.set_token_modes(token, &[regex_class_mode]);
    }
    g.copy_lexer_mode(LexerMode::DEFAULT, template_expression_mode);
    g.set_token_modes(regex_start, &[LexerMode::DEFAULT, template_expression_mode]);
    g.set_token_modes(
        template_quote,
        &[LexerMode::DEFAULT, template_mode, template_expression_mode],
    );
    for mode in [LexerMode::DEFAULT, template_expression_mode] {
        g.mode_action(
            mode,
            template_quote,
            ModeAction {
                operation: MODE_PUSH,
                target: template_mode.id(),
            },
        );
    }
    g.mode_action(
        template_mode,
        template_quote,
        ModeAction {
            operation: MODE_POP,
            target: 0,
        },
    );
    g.mode_action(
        template_mode,
        template_open,
        ModeAction {
            operation: MODE_PUSH,
            target: template_expression_mode.id(),
        },
    );
    g.mode_action(
        template_expression_mode,
        lb,
        ModeAction {
            operation: MODE_OPEN,
            target: 0,
        },
    );
    g.mode_action(
        template_expression_mode,
        rb,
        ModeAction {
            operation: MODE_CLOSE,
            target: 0,
        },
    );

    // Outside the operand mode, bare '/' remains division. '^' cannot begin a division operand.
    for mode in [LexerMode::DEFAULT, template_expression_mode] {
        g.mode_action(
            mode,
            regex_start,
            ModeAction {
                operation: MODE_PUSH,
                target: regex_mode.id(),
            },
        );
    }
    g.mode_action(
        regex_mode,
        regex_class_start,
        ModeAction {
            operation: MODE_PUSH,
            target: regex_class_mode.id(),
        },
    );
    for (mode, token) in [(regex_mode, regex_end), (regex_class_mode, regex_class_end)] {
        g.mode_action(
            mode,
            token,
            ModeAction {
                operation: MODE_POP,
                target: 0,
            },
        );
    }

    // Copy membership only after DEFAULT is complete. Template expressions keep their old actions.
    let operand_mode = g.lexer_mode("operand");
    let regex_first_mode = g.lexer_mode("regular_expression_first");
    let assertion_parameter_mode = g.lexer_mode("assertion_parameter");
    g.copy_lexer_mode(LexerMode::DEFAULT, operand_mode);
    g.copy_lexer_mode(LexerMode::DEFAULT, assertion_parameter_mode);
    for token in [identifier_token, asserts_token] {
        g.set_token_modes(
            token,
            &[LexerMode::DEFAULT, template_expression_mode, operand_mode],
        );
    }
    for token in [
        assertion_parameter_token,
        assertion_horizontal_space,
        assertion_block_comment,
    ] {
        g.set_token_modes(token, &[assertion_parameter_mode]);
    }
    g.set_token_modes(general_regex_start, &[operand_mode]);
    g.set_token_modes(regex_initial_text, &[regex_first_mode]);
    for token in [regex_escape_token, regex_class_start] {
        g.set_token_modes(token, &[regex_mode, regex_first_mode]);
    }
    for token in [slash, divide_assign] {
        g.set_token_modes(
            token,
            &[
                LexerMode::DEFAULT,
                template_expression_mode,
                assertion_parameter_mode,
            ],
        );
    }
    for token in [
        assign, lp, ls, comma, colon, arrow, kreturn, and, or, coalesce,
    ] {
        for mode in [LexerMode::DEFAULT, assertion_parameter_mode] {
            g.mode_action(
                mode,
                token,
                ModeAction {
                    operation: MODE_SWITCH,
                    target: operand_mode.id(),
                },
            );
        }
    }
    // Operand triggers and skipped whitespace/comments stay in the operand mode.
    // Every other ordinary token consumes that goal and restores DEFAULT.
    for token in [
        klet,
        kconst,
        kvar,
        kfunction,
        kif,
        kelse,
        kwhile,
        kfor,
        kof,
        kexport,
        kinterface,
        ktype,
        ktrue,
        kfalse,
        knull,
        knew,
        kclass,
        kasync,
        kawait,
        kimport,
        kfrom,
        as_token,
        kmeta,
        kthrow,
        ktry,
        kcatch,
        kfinally,
        ktypeof,
        kvoid,
        kdelete,
        kswitch,
        kcase,
        kdefault,
        kbreak,
        kkeyof,
        kis,
        kin,
        kinstanceof,
        kenum,
        kdeclare,
        kget,
        kset,
        koverride,
        nullish_assign,
        or_assign,
        and_assign,
        plus_assign,
        minus_assign,
        multiply_assign,
        remainder_assign,
        kextends,
        kimplements,
        kpublic,
        kprivate,
        kprotected,
        kstatic,
        kabstract,
        kreadonly,
        semi,
        dot,
        qdot,
        rp,
        lb,
        rb,
        rs,
        question,
        type_union,
        type_intersection,
        decorator_mark,
        plus,
        minus,
        star,
        percent,
        eq,
        neq,
        strict_eq,
        strict_neq,
        lt,
        lte,
        gt,
        gte,
        not,
        inc,
        dec,
        asserts_token,
        infer_token,
        satisfies_token,
        identifier_token,
        number,
        string,
    ] {
        for mode in [operand_mode, assertion_parameter_mode] {
            g.mode_action(
                mode,
                token,
                ModeAction {
                    operation: MODE_SWITCH,
                    target: LexerMode::DEFAULT.id(),
                },
            );
        }
    }
    // Only operand-mode asserts can introduce an assertion return predicate.
    g.mode_action(
        operand_mode,
        asserts_token,
        ModeAction {
            operation: MODE_SWITCH,
            target: assertion_parameter_mode.id(),
        },
    );
    // Horizontal ASCII trivia keeps the guard. All other trivia ends it.
    for token in [
        assertion_parameter_token,
        whitespace,
        line_comment,
        block_comment,
        slash,
        divide_assign,
    ] {
        g.mode_action(
            assertion_parameter_mode,
            token,
            ModeAction {
                operation: MODE_SWITCH,
                target: LexerMode::DEFAULT.id(),
            },
        );
    }
    // ENTER replaces the caller mode before pushing. Closing tokens then pop to DEFAULT.
    for (token, child_mode) in [
        (template_quote, template_mode),
        (regex_start, regex_mode),
        (general_regex_start, regex_first_mode),
    ] {
        g.mode_action(
            operand_mode,
            token,
            ModeAction {
                operation: MODE_ENTER,
                target: (LexerMode::DEFAULT.id() << 16) | child_mode.id(),
            },
        );
    }

    for (token, child_mode) in [(template_quote, template_mode), (regex_start, regex_mode)] {
        g.mode_action(
            assertion_parameter_mode,
            token,
            ModeAction {
                operation: MODE_ENTER,
                target: (LexerMode::DEFAULT.id() << 16) | child_mode.id(),
            },
        );
    }

    for token in [regex_initial_text, regex_escape_token] {
        g.mode_action(
            regex_first_mode,
            token,
            ModeAction {
                operation: MODE_SWITCH,
                target: regex_mode.id(),
            },
        );
    }
    g.mode_action(
        regex_first_mode,
        regex_class_start,
        ModeAction {
            operation: MODE_ENTER,
            target: (regex_mode.id() << 16) | regex_class_mode.id(),
        },
    );

    let doc = g.nonterminal("program", true);
    let stmts = g.nonterminal("statements", false);
    let stmt = g.nonterminal("statement", false);
    let non_if_stmt = g.nonterminal("non_if_statement", false);
    let control_stmt = g.nonterminal("control_statement", false);
    let matched_stmt = g.nonterminal("matched_statement", false);
    let unmatched_stmt = g.nonterminal("unmatched_statement", false);
    let unmatched_if = g.nonterminal("unmatched_if_statement", true);
    let matched_while = g.nonterminal("while_statement", true);
    let unmatched_while = g.nonterminal("unmatched_while_statement", true);
    let matched_for = g.nonterminal("for_statement", true);
    let unmatched_for = g.nonterminal("unmatched_for_statement", true);
    let decl = g.nonterminal("declaration", false);
    let export_decl = g.nonterminal("export_declaration", true);
    let import_decl = g.nonterminal("import_declaration", true);
    let import_names = g.nonterminal("import_names", false);
    let import_name = g.nonterminal("import_name", true);
    let imported_type_name = g.nonterminal("imported_type_name", true);
    let import_clause = g.nonterminal("import_clause", false);
    let export_names = g.nonterminal("export_names", false);
    let trailing_export_names = g.nonterminal("trailing_export_names", false);
    let export_name = g.nonterminal("export_name", true);
    let exported_type_name = g.nonterminal("exported_type_name", true);
    let variable = g.nonterminal("variable_declaration", true);
    let vars = g.nonterminal("variable_declarators", false);
    let var = g.nonterminal("variable_declarator", true);
    let binding_pattern = g.nonterminal("binding_pattern", true);
    let object_binding_pattern = g.nonterminal("object_binding_pattern", true);
    let binding_properties = g.nonterminal("binding_properties", false);
    let binding_property = g.nonterminal("binding_property", true);
    let rest_binding = g.nonterminal("rest_binding", true);
    let array_binding_pattern = g.nonterminal("array_binding_pattern", true);
    let array_binding_contents = g.nonterminal("array_binding_contents", false);
    let array_binding_tail = g.nonterminal("array_binding_tail", false);
    let binding_element = g.nonterminal("binding_element", true);
    let array_rest_binding = g.nonterminal("array_rest_binding", true);
    let function = g.nonterminal("function_declaration", true);
    let function_expression = g.nonterminal("function_expression", true);
    let params = g.nonterminal("parameters", false);
    let runtime_params = g.nonterminal("runtime_parameters", false);
    let runtime_param_list = g.nonterminal("runtime_parameter_list", false);
    let trailing_runtime_param_list = g.nonterminal("trailing_runtime_parameter_list", false);
    let runtime_param = g.nonterminal("runtime_parameter", true);
    let typed_arrow_params = g.nonterminal("typed_arrow_parameters", false);
    let typed_arrow_param = g.nonterminal("typed_arrow_parameter", true);
    let typed_object_arrow_parameter = g.nonterminal("typed_object_arrow_parameter", true);
    let untyped_arrow_tail = g.nonterminal("untyped_arrow_tail", false);
    let untyped_arrow_param = g.nonterminal("untyped_arrow_parameter", true);
    let untyped_rest_arrow_param = g.nonterminal("untyped_rest_arrow_parameter", true);
    let arrow_function = g.nonterminal("arrow_function", true);
    let arrow_body = g.nonterminal("arrow_body", false);
    let param = g.nonterminal("parameter", true);
    let param_modifiers = g.nonterminal("parameter_modifiers", false);
    let nonempty_param_modifiers = g.nonterminal("nonempty_parameter_modifiers", false);
    let param_list = g.nonterminal("parameter_list", false);
    let trailing_param_list = g.nonterminal("trailing_parameter_list", false);
    let block = g.nonterminal("statement_block", true);
    let switch_statement = g.nonterminal("switch_statement", true);
    let switch_clauses = g.nonterminal("switch_clauses", false);
    let switch_clause = g.nonterminal("switch_clause", true);
    let break_statement = g.nonterminal("break_statement", true);
    let ty = g.nonterminal("type", true);
    let property_keyword_identifier_name = g.nonterminal("property_keyword_identifier_name", false);
    let property_keyword_identifier = g.nonterminal("property_keyword_identifier", false);
    let void_type_qualified_name = g.nonterminal("void_type_qualified_name", false);
    let void_type_identifier_name = g.nonterminal("void_type_identifier_name", false);
    let void_type_identifier = g.nonterminal("void_type_identifier", false);
    let type_qualified_name = g.nonterminal("type_qualified_name", false);
    let type_identifier_name = g.nonterminal("type_identifier_name", false);
    let type_identifier = g.nonterminal("type_identifier", false);
    let function_type = g.nonterminal("function_type", true);
    let constructor_type = g.nonterminal("constructor_type", true);
    let parenthesized_type = g.nonterminal("parenthesized_type", true);
    let parenthesized_type_query = g.nonterminal("parenthesized_type_query", true);
    let typeof_type_query = g.nonterminal("typeof_type_query", true);
    let template_literal_type = g.nonterminal("template_literal_type", true);
    let template_type_parts = g.nonterminal("template_type_parts", true);
    let template_type_substitution = g.nonterminal("template_type_substitution", true);
    let tuple_type = g.nonterminal("tuple_type", true);
    let tuple_elements = g.nonterminal("tuple_elements", false);
    let trailing_tuple_elements = g.nonterminal("trailing_tuple_elements", false);
    let tuple_element = g.nonterminal("tuple_element", false);
    let named_tuple_element = g.nonterminal("named_tuple_element", true);
    let optional_tuple_type = g.nonterminal("optional_tuple_type", true);
    let rest_tuple_type = g.nonterminal("rest_tuple_type", true);
    let parenthesized_nontrivial_intersection =
        g.nonterminal("parenthesized_nontrivial_intersection", true);
    let keyof_type = g.nonterminal("keyof_type", true);
    let infer_type = g.nonterminal("infer_type", true);
    let mapped_type = g.nonterminal("mapped_type", true);
    let mapped_type_member = g.nonterminal("mapped_type_member", true);
    let mapped_type_optional = g.nonterminal("mapped_type_optional", false);
    let mapped_type_terminator = g.nonterminal("mapped_type_terminator", false);
    let conditional_type = g.nonterminal("conditional_type", true);
    let type_predicate = g.nonterminal("type_predicate", true);
    let assertion_predicate = g.nonterminal("assertion_predicate", true);
    let assertion_type_predicate = g.nonterminal("assertion_type_predicate", true);
    let assertion_parameter_name = g.nonterminal("assertion_parameter_name", false);
    let assertion_parameter_identifier = g.nonterminal("assertion_parameter_identifier", false);
    let parenthesized_union = g.nonterminal("parenthesized_union", false);
    let union = g.nonterminal("union_type", false);
    let readonly_union_member = g.nonterminal("readonly_intersection_type", false);
    let readonly_type = g.nonterminal("readonly_type", true);
    let leading_union = g.nonterminal("leading_union_type", true);
    let leading_intersection = g.nonterminal("leading_intersection_type", true);
    let type_atom = g.nonterminal("type_atom", false);
    let intersection = g.nonterminal("intersection_type", false);
    let type_postfix = g.nonterminal("type_postfix", false);
    let type_arguments = g.nonterminal("type_arguments", false);
    let generic_parameters = g.nonterminal("generic_parameters", true);
    let generic_parameter_list = g.nonterminal("generic_parameter_list", false);
    let trailing_generic_parameter_list = g.nonterminal("trailing_generic_parameter_list", false);
    let generic_parameter = g.nonterminal("generic_parameter", true);
    let type_list = g.nonterminal("type_list", false);
    let interface = g.nonterminal("interface_declaration", true);
    let members = g.nonterminal("interface_members", false);
    let member_list = g.nonterminal("interface_member_list", false);
    let final_member = g.nonterminal("final_property_signature", true);
    let member = g.nonterminal("property_signature", true);
    let method_signature = g.nonterminal("method_signature", true);
    let final_method_signature = g.nonterminal("final_method_signature", true);
    let call_signature = g.nonterminal("call_signature", true);
    let final_call_signature = g.nonterminal("final_call_signature", true);
    let construct_signature = g.nonterminal("construct_signature", true);
    let final_construct_signature = g.nonterminal("final_construct_signature", true);
    let index_signature = g.nonterminal("index_signature", true);
    let final_index_signature = g.nonterminal("final_index_signature", true);
    let computed_type_property = g.nonterminal("computed_type_property", true);
    let computed_type_expr = g.nonterminal("computed_type_expression", true);
    let computed_type_assignment = g.nonterminal("computed_type_assignment_expression", false);
    let computed_type_or = g.nonterminal("computed_type_logical_or_expression", false);
    let computed_type_and = g.nonterminal("computed_type_logical_and_expression", false);
    let computed_type_equality = g.nonterminal("computed_type_equality_expression", false);
    let computed_type_compare = g.nonterminal("computed_type_comparison_expression", false);
    let computed_type_relational = g.nonterminal("computed_type_relational_expression", false);
    let computed_type_additive = g.nonterminal("computed_type_additive_expression", false);
    let computed_type_multiply = g.nonterminal("computed_type_multiplicative_expression", false);
    let computed_type_unary = g.nonterminal("computed_type_unary_expression", false);
    let computed_type_postfix = g.nonterminal("computed_type_postfix_expression", true);
    let computed_type_base_postfix = g.nonterminal("computed_type_base_postfix_expression", true);
    let computed_type_primary = g.nonterminal("computed_type_primary_expression", false);
    let alias = g.nonterminal("type_alias_declaration", true);
    let enumeration = g.nonterminal("enum_declaration", true);
    let enum_members = g.nonterminal("enum_members", false);
    let enum_member_list = g.nonterminal("enum_member_list", false);
    let enum_member = g.nonterminal("enum_member", true);
    let class = g.nonterminal("class_declaration", true);
    let class_expression = g.nonterminal("class_expression", true);
    let class_modifiers = g.nonterminal("class_modifiers", false);
    let class_extends = g.nonterminal("class_extends", false);
    let class_expression_extends = g.nonterminal("class_expression_extends", false);
    let class_expression_implements = g.nonterminal("class_expression_implements", false);
    let decorators = g.nonterminal("decorators", false);
    let decorator = g.nonterminal("decorator", true);
    let qualified_name = g.nonterminal("qualified_name", false);
    let indexed_constructor_target = g.nonterminal("indexed_constructor_target", false);
    let implements_list = g.nonterminal("implements_list", false);
    let member_modifiers = g.nonterminal("member_modifiers", false);
    let class_members = g.nonterminal("class_members", false);
    let class_member = g.nonterminal("class_member", true);
    let async_field_identifier = g.nonterminal("async_field_identifier", true);
    let contextual_field_identifier = g.nonterminal("contextual_field_identifier", false);
    let get_accessor = g.nonterminal("get_accessor", true);
    let set_accessor = g.nonterminal("set_accessor", true);
    let setter_parameter = g.nonterminal("setter_parameter", true);
    let decorated_declaration = g.nonterminal("decorated_declaration", false);
    let ret = g.nonterminal("return_statement", true);
    let matched_if = g.nonterminal("if_statement", true);
    let expr = g.nonterminal("expression", true);
    let assignment_expr = g.nonterminal("assignment_expression", false);
    let conditional = g.nonterminal("conditional_expression", true);
    let statement_conditional = g.nonterminal("statement_conditional_expression", true);
    let parenthesized_name = g.nonterminal("parenthesized_identifier", true);
    let parenthesized_default = g.nonterminal("parenthesized_default_assignment", true);
    let parenthesized_sequence = g.nonterminal("parenthesized_sequence_expression", true);
    let sequence_expression = g.nonterminal("sequence_expression", true);
    let bare_assignment = g.nonterminal("identifier_assignment", true);
    let bare_name = g.nonterminal("parenthesized_identifier_expression", false);
    let nonbare_assignment = g.nonterminal("parenthesized_assignment_expression", false);
    let nonbare_conditional = g.nonterminal("parenthesized_conditional_expression", true);
    let nonbare_or = g.nonterminal("parenthesized_logical_or_expression", false);
    let nonbare_and = g.nonterminal("parenthesized_logical_and_expression", false);
    let nonbare_equality = g.nonterminal("parenthesized_equality_expression", false);
    let nonbare_compare = g.nonterminal("parenthesized_comparison_expression", false);
    let nonbare_relational = g.nonterminal("parenthesized_relational_expression", false);
    let nonbare_additive = g.nonterminal("parenthesized_additive_expression", false);
    let nonbare_multiply = g.nonterminal("parenthesized_multiplicative_expression", false);
    let nonbare_unary = g.nonterminal("parenthesized_unary_expression", false);
    let nonbare_postfix = g.nonterminal("parenthesized_postfix_expression", true);
    let nonbare_primary = g.nonterminal("parenthesized_primary_expression", false);
    let parenthesized_object_candidate = g.nonterminal("parenthesized_object_candidate", true);
    let candidate_expr = g.nonterminal("object_candidate_expression", true);
    let candidate_expr_list = g.nonterminal("candidate_expression_list", false);
    let candidate_assignment = g.nonterminal("object_candidate_assignment_expression", false);
    let candidate_or = g.nonterminal("object_candidate_logical_or_expression", false);
    let candidate_and = g.nonterminal("object_candidate_logical_and_expression", false);
    let candidate_equality = g.nonterminal("object_candidate_equality_expression", false);
    let candidate_compare = g.nonterminal("object_candidate_comparison_expression", false);
    let candidate_relational = g.nonterminal("object_candidate_relational_expression", false);
    let candidate_additive = g.nonterminal("object_candidate_additive_expression", false);
    let candidate_multiply = g.nonterminal("object_candidate_multiplicative_expression", false);
    let candidate_unary = g.nonterminal("object_candidate_unary_expression", false);
    let candidate_postfix = g.nonterminal("object_candidate_postfix_expression", true);
    let candidate_primary = g.nonterminal("object_candidate_primary_expression", false);
    let candidate_array = g.nonterminal("candidate_array", true);
    let noncandidate_array = g.nonterminal("noncandidate_array", true);
    let candidate_array_elements = g.nonterminal("candidate_array_elements", false);
    let candidate_array_tail = g.nonterminal("candidate_array_tail", false);
    let noncandidate_array_elements = g.nonterminal("noncandidate_array_elements", false);
    let array_element_tail = g.nonterminal("array_element_tail", false);
    let array_identifier_expr = g.nonterminal("array_identifier_expression", true);
    let array_identifier_assignment =
        g.nonterminal("array_identifier_assignment_expression", false);
    let array_identifier_or = g.nonterminal("array_identifier_logical_or_expression", false);
    let array_identifier_and = g.nonterminal("array_identifier_logical_and_expression", false);
    let array_identifier_equality = g.nonterminal("array_identifier_equality_expression", false);
    let array_identifier_compare = g.nonterminal("array_identifier_comparison_expression", false);
    let array_identifier_relational =
        g.nonterminal("array_identifier_relational_expression", false);
    let array_identifier_additive = g.nonterminal("array_identifier_additive_expression", false);
    let array_identifier_multiply =
        g.nonterminal("array_identifier_multiplicative_expression", false);
    let array_identifier_unary = g.nonterminal("array_identifier_unary_expression", false);
    let array_identifier_postfix = g.nonterminal("array_identifier_postfix_expression", true);
    let array_identifier_primary = g.nonterminal("array_identifier_primary_expression", false);
    let array_value_expr = g.nonterminal("array_value_expression", true);
    let array_value_assignment = g.nonterminal("array_value_assignment_expression", false);
    let array_value_conditional = g.nonterminal("array_value_conditional_expression", true);
    let array_value_or = g.nonterminal("array_value_logical_or_expression", false);
    let array_value_and = g.nonterminal("array_value_logical_and_expression", false);
    let array_value_equality = g.nonterminal("array_value_equality_expression", false);
    let array_value_compare = g.nonterminal("array_value_comparison_expression", false);
    let array_value_relational = g.nonterminal("array_value_relational_expression", false);
    let array_value_additive = g.nonterminal("array_value_additive_expression", false);
    let array_value_multiply = g.nonterminal("array_value_multiplicative_expression", false);
    let array_value_unary = g.nonterminal("array_value_unary_expression", false);
    let array_value_postfix = g.nonterminal("array_value_postfix_expression", true);
    let array_value_primary = g.nonterminal("array_value_primary_expression", false);
    let nullish = g.nonterminal("nullish_expression", true);
    let statement_nullish = g.nonterminal("statement_nullish_expression", true);
    let compound_assignment = g.nonterminal("compound_assignment_operator", false);
    let statement_expr = g.nonterminal("statement_expression", false);
    let statement_assignment = g.nonterminal("statement_assignment", false);
    let statement_logical_or = g.nonterminal("statement_logical_or", false);
    let statement_logical_and = g.nonterminal("statement_logical_and", false);
    let statement_equality = g.nonterminal("statement_equality", false);
    let statement_compare = g.nonterminal("statement_compare", false);
    let statement_relational = g.nonterminal("statement_relational", false);
    let statement_asserted_compare = g.nonterminal("statement_asserted_compare", false);
    let statement_satisfies_expression = g.nonterminal("statement_satisfies_expression", true);
    let statement_additive = g.nonterminal("statement_additive", false);
    let statement_multiply = g.nonterminal("statement_multiply", false);
    let statement_unary = g.nonterminal("statement_unary", false);
    let statement_postfix = g.nonterminal("statement_postfix_expression", true);
    let statement_taggable_postfix = g.nonterminal("statement_taggable_postfix_expression", true);
    let statement_tagged_template = g.nonterminal("statement_tagged_template_expression", true);
    let statement_primary = g.nonterminal("statement_primary", false);
    let statement_call = g.nonterminal("statement_call_expression", true);
    let object_literal = g.nonterminal("object_literal", true);
    let candidate_object = g.nonterminal("candidate_object", true);
    let noncandidate_object = g.nonterminal("noncandidate_object", true);
    let import_meta = g.nonterminal("import_meta", true);
    let type_assertion = g.nonterminal("type_assertion", true);
    let keyof_type_assertion = g.nonterminal("keyof_type_assertion", true);
    let assertion_intersection = g.nonterminal("assertion_intersection", true);
    let assertion_union = g.nonterminal("assertion_union", true);
    let leading_assertion_union = g.nonterminal("leading_assertion_union", true);
    let leading_assertion_intersection = g.nonterminal("leading_assertion_intersection", true);
    let function_type_assertion = g.nonterminal("function_type_assertion", true);
    let function_assertion_intersection = g.nonterminal("function_assertion_intersection", true);
    let conditional_type_assertion = g.nonterminal("conditional_type_assertion", true);
    let assertion_target = g.nonterminal("assertion_target", true);
    let candidate_object_properties = g.nonterminal("candidate_object_properties", false);
    let candidate_object_property_tail = g.nonterminal("candidate_object_property_tail", false);
    let noncandidate_object_properties = g.nonterminal("noncandidate_object_properties", false);
    let object_property_tail = g.nonterminal("object_property_tail", false);
    let object_list_line_trivia = g.nonterminal("object_list_line_trivia", false);
    let object_property = g.nonterminal("object_property", true);
    let shorthand_property = g.nonterminal("shorthand_property", true);
    let nonshorthand_property = g.nonterminal("nonshorthand_property", true);
    let spread_property = g.nonterminal("spread_property", true);
    let spread_element = g.nonterminal("spread_element", true);
    let non_null = g.nonterminal("non_null_expression", true);
    let statement_non_null = g.nonterminal("statement_non_null_expression", true);
    let object_method = g.nonterminal("object_method", true);
    let computed_property = g.nonterminal("computed_property", true);
    let logical_or = g.nonterminal("logical_or_expression", false);
    let logical_and = g.nonterminal("logical_and_expression", false);
    let bitwise_or = g.nonterminal("bitwise_or_expression", true);
    let statement_bitwise_or = g.nonterminal("statement_bitwise_or_expression", true);
    let equality = g.nonterminal("equality_expression", false);
    let compare = g.nonterminal("comparison_expression", false);
    let relational = g.nonterminal("relational_expression", false);
    let asserted_compare = g.nonterminal("asserted_comparison_expression", false);
    let satisfies_expression = g.nonterminal("satisfies_expression", true);
    let additive = g.nonterminal("additive_expression", false);
    let multiply = g.nonterminal("multiplicative_expression", false);
    let unary = g.nonterminal("unary_expression", false);
    let postfix = g.nonterminal("postfix_expression", true);
    let taggable_postfix = g.nonterminal("taggable_postfix_expression", true);
    let tagged_template = g.nonterminal("tagged_template_expression", true);
    let primary = g.nonterminal("primary_expression", false);
    let template_string = g.nonterminal("template_string", true);
    let template_parts = g.nonterminal("template_parts", false);
    let template_substitution = g.nonterminal("template_substitution", true);
    let regular_expression = g.nonterminal("regular_expression", true);
    let regex_body = g.nonterminal("regular_expression_body", false);
    let regex_item = g.nonterminal("regular_expression_item", false);
    let regex_character = g.nonterminal("regular_expression_character", true);
    let regex_escape = g.nonterminal("regular_expression_escape", true);
    let regex_class = g.nonterminal("regular_expression_class", true);
    let regex_class_body = g.nonterminal("regular_expression_class_body", false);
    let regex_class_item = g.nonterminal("regular_expression_class_item", false);
    let regex_class_character = g.nonterminal("regular_expression_class_character", true);
    let regex_class_escape = g.nonterminal("regular_expression_class_escape", true);
    let args = g.nonterminal("arguments", false);
    let arglist = g.nonterminal("argument_list", false);
    let trailing_arglist = g.nonterminal("trailing_argument_list", false);
    let argument = g.nonterminal("argument", true);
    let elements = g.nonterminal("array_elements", false);
    let call = g.nonterminal("call_expression", true);
    let dynamic_import = g.nonterminal("dynamic_import_expression", true);
    let import_options = g.nonterminal("import_options", true);
    let opttype = g.nonterminal("optional_type", false);
    let optinit = g.nonterminal("optional_initializer", false);
    let optreturn = g.nonterminal("optional_return_type", false);
    let optelse = g.nonterminal("optional_else", false);
    let open_else = g.nonterminal("unmatched_optional_else", false);
    let empty_else = g.nonterminal("empty_optional_else", false);
    let try_statement = g.nonterminal("try_statement", true);
    let catch_clause = g.nonterminal("catch_clause", true);
    let finally_clause = g.nonterminal("finally_clause", true);

    g.production(doc, [stmts]);
    for token in [
        identifier_token,
        asserts_token,
        kget,
        kset,
        koverride,
        kkeyof,
        infer_token,
        satisfies_token,
    ] {
        g.production(identifier, [token]);
    }
    g.production(identifier_name, [identifier]);
    g.production(identifier_name, [kof]);
    g.production(identifier_name, [ktype]);
    g.production(identifier_name, [kmeta]);
    g.production(identifier_name, [kfrom]);
    g.production(property_name, [identifier_name]);
    g.production(property_name, [void_type_identifier_name]);
    g.production(property_name, [property_keyword_identifier_name]);
    g.production(
        property_keyword_identifier_name,
        [property_keyword_identifier],
    );
    for token in [kswitch, kcase, kdefault, kbreak, kdelete, kis] {
        g.production(property_keyword_identifier, [token]);
    }
    for token in [ktrue, kfalse] {
        g.production(property_name, [token]);
    }
    for token in [kthrow, ktypeof, kin, kinstanceof, kfor] {
        g.production(property_name, [token]);
    }
    for token in [ktry, kcatch, kfinally] {
        g.production(property_name, [token]);
    }
    for token in [kpublic, kprivate, kprotected, kstatic, kabstract, kreadonly] {
        g.production(property_name, [token]);
    }
    g.production(stmts, []);
    g.production(stmts, [stmts, stmt]);
    if let (Some(line_terminator), Some(semicolon_linebreak)) =
        (line_terminator, semicolon_linebreak)
    {
        g.production(stmts, [stmts, line_terminator]);
        g.production(non_if_stmt, [statement_expr, line_terminator]);
        g.production(non_if_stmt, [statement_expr, semicolon_linebreak]);
        g.production(non_if_stmt, [kthrow, expr, semicolon_linebreak]);
        g.production(variable, [klet, vars, line_terminator]);
        g.production(variable, [kconst, vars, line_terminator]);
        g.production(variable, [kvar, vars, line_terminator]);
        g.production(variable, [klet, vars, semicolon_linebreak]);
        g.production(variable, [kconst, vars, semicolon_linebreak]);
        g.production(variable, [kvar, vars, semicolon_linebreak]);
        g.production(ret, [kreturn, line_terminator]);
        g.production(ret, [kreturn, expr, line_terminator]);
        g.production(ret, [kreturn, semicolon_linebreak]);
        g.production(ret, [kreturn, expr, semicolon_linebreak]);
        if let Some(plus_linebreak) = plus_linebreak {
            g.production(additive, [additive, plus_linebreak, multiply]);
            g.production(
                statement_additive,
                [statement_additive, plus_linebreak, statement_multiply],
            );
        }
        if let Some(linebreak_plus) = linebreak_plus {
            g.production(additive, [additive, linebreak_plus, multiply]);
            g.production(
                statement_additive,
                [statement_additive, linebreak_plus, statement_multiply],
            );
        }
    }
    g.production(stmt, [decl]);
    g.production(stmt, [decorated_declaration]);
    g.production(stmt, [export_decl]);
    g.production(stmt, [import_decl]);
    g.production(stmt, [variable]);
    g.production(stmt, [matched_stmt]);
    g.production(stmt, [unmatched_stmt]);
    g.production(non_if_stmt, [ret]);
    g.production(non_if_stmt, [kthrow, expr, semi]);
    g.production(non_if_stmt, [try_statement]);
    g.production(non_if_stmt, [switch_statement]);
    g.production(non_if_stmt, [break_statement]);
    g.production(non_if_stmt, [block]);
    g.production(non_if_stmt, [statement_expr, semi]);
    g.production(matched_stmt, [non_if_stmt]);
    g.production(matched_stmt, [matched_if]);
    g.production(matched_stmt, [matched_while]);
    g.production(matched_stmt, [matched_for]);
    g.production(control_stmt, [matched_stmt]);
    g.production(control_stmt, [unmatched_stmt]);
    g.production(unmatched_stmt, [unmatched_if]);
    g.production(unmatched_stmt, [unmatched_while]);
    g.production(unmatched_stmt, [unmatched_for]);
    g.production(export_decl, [kexport, decl]);
    g.production(export_decl, [decorators, kexport, class]);
    g.production(export_decl, [kexport, variable]);
    g.production(export_decl, [kexport, kdefault, expr, semi]);
    g.production(export_decl, [kexport, lb, export_names, rb, semi]);
    g.production(export_decl, [kexport, lb, trailing_export_names, rb, semi]);
    g.production(
        export_decl,
        [kexport, lb, export_names, rb, kfrom, string, semi],
    );
    g.production(
        export_decl,
        [kexport, lb, trailing_export_names, rb, kfrom, string, semi],
    );
    g.production(export_decl, [kexport, ktype, lb, export_names, rb, semi]);
    g.production(
        export_decl,
        [kexport, ktype, lb, trailing_export_names, rb, semi],
    );
    g.production(
        export_decl,
        [kexport, ktype, lb, export_names, rb, kfrom, string, semi],
    );
    g.production(
        export_decl,
        [
            kexport,
            ktype,
            lb,
            trailing_export_names,
            rb,
            kfrom,
            string,
            semi,
        ],
    );
    g.production(export_decl, [kexport, star, kfrom, string, semi]);
    g.production(export_names, [export_name]);
    g.production(export_names, [export_names, comma, export_name]);
    g.production(trailing_export_names, [export_names, comma]);
    g.production(export_name, [identifier_name]);
    g.production(export_name, [identifier_name, as_token, identifier_name]);
    g.production(export_name, [exported_type_name]);
    g.production(exported_type_name, [ktype, identifier]);
    g.production(
        exported_type_name,
        [ktype, identifier, as_token, identifier],
    );
    g.production(import_decl, [kimport, import_clause, kfrom, string, semi]);
    g.production(
        import_decl,
        [kimport, ktype, lb, import_names, rb, kfrom, string, semi],
    );
    g.production(
        import_decl,
        [
            kimport, ktype, star, as_token, identifier, kfrom, string, semi,
        ],
    );
    g.production(import_decl, [kimport, string, semi]);
    g.production(import_clause, [identifier]);
    g.production(import_clause, [identifier, comma, lb, import_names, rb]);
    g.production(import_clause, [lb, import_names, rb]);
    g.production(import_clause, [star, as_token, identifier]);
    g.production(import_names, [import_name]);
    g.production(import_names, [import_names, comma, import_name]);
    g.production(import_names, [import_names, comma]);
    g.production(import_name, [identifier_name]);
    g.production(import_name, [identifier_name, as_token, identifier_name]);
    g.production(import_name, [imported_type_name]);
    g.production(imported_type_name, [ktype, identifier]);
    g.production(
        imported_type_name,
        [ktype, identifier, as_token, identifier],
    );
    g.production(decl, [function]);
    if typescript {
        g.production(decl, [interface]);
        g.production(decl, [alias]);
        g.production(decl, [enumeration]);
        g.production(decl, [kconst, enumeration]);
        g.production(decl, [kdeclare, class]);
        g.production(decl, [kdeclare, variable]);
    }
    g.production(decl, [class]);
    g.production(decl, [kdeclare, alias]);
    g.production(decorated_declaration, [decorators, class]);
    g.production(variable, [klet, vars, semi]);
    g.production(variable, [kconst, vars, semi]);
    g.production(variable, [kvar, vars, semi]);
    g.production(vars, [var]);
    g.production(vars, [vars, comma, var]);
    g.production(var, [binding_pattern, opttype, optinit]);
    g.production(var, [identifier_name, not, colon, ty]);
    g.production(binding_pattern, [identifier_name]);
    g.production(binding_pattern, [object_binding_pattern]);
    g.production(binding_pattern, [array_binding_pattern]);
    g.production(array_binding_pattern, [ls, array_binding_contents, rs]);
    g.production(array_binding_contents, []);
    g.production(array_binding_contents, [comma, array_binding_contents]);
    g.production(
        array_binding_contents,
        [binding_element, array_binding_tail],
    );
    g.production(array_binding_contents, [array_rest_binding]);
    g.production(array_binding_tail, []);
    g.production(array_binding_tail, [comma, array_binding_contents]);
    g.production(binding_element, [binding_pattern, optinit]);
    g.production(array_rest_binding, [dot, dot, dot, binding_pattern]);
    g.production(object_binding_pattern, [lb, binding_properties, rb]);
    g.production(object_binding_pattern, [lb, binding_properties, comma, rb]);
    g.production(object_binding_pattern, [lb, rb]);
    g.production(object_binding_pattern, [lb, rest_binding, rb]);
    g.production(
        object_binding_pattern,
        [lb, binding_properties, comma, rest_binding, rb],
    );
    g.production(binding_properties, [binding_property]);
    g.production(
        binding_properties,
        [binding_properties, comma, binding_property],
    );
    g.production(binding_property, [identifier_name]);
    g.production(binding_property, [identifier_name, assign, expr]);
    g.production(binding_property, [identifier_name, colon, binding_pattern]);
    g.production(
        binding_property,
        [identifier_name, colon, binding_pattern, assign, expr],
    );
    g.production(
        binding_property,
        [void_type_identifier_name, colon, binding_pattern],
    );
    g.production(
        binding_property,
        [property_keyword_identifier_name, colon, binding_pattern],
    );
    g.production(
        binding_property,
        [
            property_keyword_identifier_name,
            colon,
            binding_pattern,
            assign,
            expr,
        ],
    );
    g.production(
        binding_property,
        [
            void_type_identifier_name,
            colon,
            binding_pattern,
            assign,
            expr,
        ],
    );
    g.production(rest_binding, [dot, dot, dot, identifier_name]);
    g.production(opttype, []);
    if typescript {
        g.production(opttype, [colon, ty]);
        g.production(opttype, [colon, readonly_type]);
    }
    g.production(optinit, []);
    g.production(optinit, [assign, expr]);
    g.production(
        function,
        [
            kfunction,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        function,
        [
            kfunction,
            identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        function,
        [
            kasync,
            kfunction,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        function,
        [
            kasync,
            kfunction,
            identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        function_expression,
        [kfunction, lp, runtime_params, rp, optreturn, block],
    );
    for prefix in [vec![kfunction], vec![kasync, kfunction]] {
        for generic in [false, true] {
            let mut signature = prefix.clone();
            signature.push(identifier);
            if generic {
                signature.push(generic_parameters);
            }
            signature.extend([lp, runtime_params, rp, optreturn, semi]);
            g.production(function, signature);
        }
    }
    g.production(
        function_expression,
        [
            kfunction,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        function_expression,
        [kasync, kfunction, lp, runtime_params, rp, optreturn, block],
    );
    g.production(
        function_expression,
        [
            kasync,
            kfunction,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(params, []);
    g.production(params, [param_list]);
    g.production(params, [trailing_param_list]);
    g.production(runtime_params, []);
    g.production(runtime_params, [runtime_param_list]);
    g.production(runtime_params, [trailing_runtime_param_list]);
    g.production(runtime_param_list, [runtime_param]);
    g.production(
        runtime_param_list,
        [runtime_param_list, comma, runtime_param],
    );
    g.production(trailing_runtime_param_list, [runtime_param_list, comma]);
    g.production(runtime_param, [param]);
    g.production(runtime_param, [object_binding_pattern, opttype, optinit]);
    g.production(
        runtime_param,
        [decorators, object_binding_pattern, opttype, optinit],
    );
    g.production(runtime_param, [array_binding_pattern, opttype, optinit]);
    g.production(param_list, [param]);
    g.production(param_list, [param_list, comma, param]);
    g.production(trailing_param_list, [param_list, comma]);
    g.production(param, [identifier_name, opttype, optinit]);
    g.production(
        param,
        [nonempty_param_modifiers, identifier_name, opttype, optinit],
    );
    g.production(param, [dot, dot, dot, identifier_name, opttype]);
    g.production(param, [identifier_name, question, opttype, optinit]);
    g.production(
        param,
        [
            nonempty_param_modifiers,
            identifier_name,
            question,
            opttype,
            optinit,
        ],
    );
    g.production(
        param,
        [
            decorators,
            param_modifiers,
            identifier_name,
            opttype,
            optinit,
        ],
    );
    g.production(
        param,
        [
            decorators,
            param_modifiers,
            identifier_name,
            question,
            opttype,
            optinit,
        ],
    );
    g.production(param_modifiers, []);
    for modifier in [kpublic, kprivate, kprotected, kreadonly] {
        g.production(param_modifiers, [param_modifiers, modifier]);
        g.production(nonempty_param_modifiers, [modifier]);
        g.production(
            nonempty_param_modifiers,
            [nonempty_param_modifiers, modifier],
        );
    }
    g.production(typed_arrow_params, [typed_arrow_param]);
    g.production(
        typed_arrow_params,
        [typed_arrow_param, comma, untyped_arrow_tail],
    );
    g.production(
        typed_arrow_params,
        [bare_name, question, comma, untyped_arrow_tail],
    );
    g.production(typed_arrow_params, [typed_arrow_param, comma]);
    g.production(typed_arrow_param, [bare_name, colon, ty]);
    g.production(typed_arrow_param, [candidate_array, colon, ty]);
    g.production(typed_arrow_param, [dot, dot, dot, bare_name, colon, ty]);
    g.production(typed_arrow_param, [bare_name, question, colon, ty]);
    g.production(
        typed_arrow_param,
        [bare_name, colon, ty, assign, assignment_expr],
    );
    g.production(typed_object_arrow_parameter, [candidate_object, colon, ty]);
    g.production(untyped_arrow_tail, [untyped_arrow_param]);
    g.production(
        untyped_arrow_tail,
        [untyped_arrow_param, comma, untyped_arrow_tail],
    );
    g.production(untyped_arrow_tail, [untyped_arrow_param, comma]);
    // Untyped rest ends the tail. It cannot take a default or a following comma.
    g.production(untyped_arrow_tail, [untyped_rest_arrow_param]);
    g.production(untyped_rest_arrow_param, [dot, dot, dot, bare_name]);
    g.production(untyped_arrow_param, [identifier_name]);
    g.production(untyped_arrow_param, [typed_arrow_param]);
    g.production(untyped_arrow_param, [bare_assignment]);
    g.production(untyped_arrow_param, [object_binding_pattern, optinit]);
    g.production(arrow_body, [block]);
    g.production(arrow_body, [statement_assignment]);
    g.production(arrow_body, [class_expression]);
    g.production(optreturn, []);
    if typescript {
        g.production(optreturn, [colon, ty]);
        g.production(optreturn, [colon, type_predicate]);
        g.production(optreturn, [colon, assertion_predicate]);
    }
    g.production(block, [lb, stmts, rb]);
    g.production(
        switch_statement,
        [kswitch, lp, expr, rp, lb, switch_clauses, rb],
    );
    g.production(switch_clauses, []);
    g.production(switch_clauses, [switch_clauses, switch_clause]);
    g.production(switch_clause, [kcase, expr, colon, stmts]);
    g.production(switch_clause, [kdefault, colon, stmts]);
    g.production(break_statement, [kbreak, semi]);
    g.production(ret, [kreturn, semi]);
    g.production(ret, [kreturn, expr, semi]);
    g.production(matched_if, [kif, lp, expr, rp, matched_stmt, optelse]);
    g.production(unmatched_if, [kif, lp, expr, rp, control_stmt, empty_else]);
    g.production(unmatched_if, [kif, lp, expr, rp, matched_stmt, open_else]);
    g.production(try_statement, [ktry, block, catch_clause]);
    g.production(try_statement, [ktry, block, finally_clause]);
    g.production(try_statement, [ktry, block, catch_clause, finally_clause]);
    g.production(catch_clause, [kcatch, lp, identifier_name, rp, block]);
    g.production(catch_clause, [kcatch, block]);
    g.production(finally_clause, [kfinally, block]);
    g.production(optelse, [kelse, matched_stmt]);
    g.production(open_else, [kelse, unmatched_stmt]);
    g.production(empty_else, []);
    g.production(matched_while, [kwhile, lp, expr, rp, matched_stmt]);
    g.production(unmatched_while, [kwhile, lp, expr, rp, unmatched_stmt]);
    for operator in [kof, kin] {
        for declaration in [klet, kconst, kvar] {
            g.production(
                matched_for,
                [
                    kfor,
                    lp,
                    declaration,
                    binding_pattern,
                    operator,
                    expr,
                    rp,
                    matched_stmt,
                ],
            );
            g.production(
                unmatched_for,
                [
                    kfor,
                    lp,
                    declaration,
                    binding_pattern,
                    operator,
                    expr,
                    rp,
                    unmatched_stmt,
                ],
            );
        }
    }
    for declaration in [klet, kconst, kvar] {
        g.production(
            matched_for,
            [
                kfor,
                kawait,
                lp,
                declaration,
                binding_pattern,
                kof,
                expr,
                rp,
                matched_stmt,
            ],
        );
        g.production(
            unmatched_for,
            [
                kfor,
                kawait,
                lp,
                declaration,
                binding_pattern,
                kof,
                expr,
                rp,
                unmatched_stmt,
            ],
        );
    }
    g.production(
        matched_for,
        [kfor, lp, identifier, kof, expr, rp, matched_stmt],
    );
    g.production(
        unmatched_for,
        [kfor, lp, identifier, kof, expr, rp, unmatched_stmt],
    );
    for token in [klet, kconst, kvar] {
        g.production(
            matched_for,
            [
                kfor,
                lp,
                token,
                vars,
                semi,
                expr,
                semi,
                expr,
                rp,
                matched_stmt,
            ],
        );
        g.production(
            unmatched_for,
            [
                kfor,
                lp,
                token,
                vars,
                semi,
                expr,
                semi,
                expr,
                rp,
                unmatched_stmt,
            ],
        );
    }
    g.production(
        matched_for,
        [kfor, lp, expr, semi, expr, semi, expr, rp, matched_stmt],
    );
    g.production(
        unmatched_for,
        [kfor, lp, expr, semi, expr, semi, expr, rp, unmatched_stmt],
    );
    g.production(ty, [union]);
    g.production(ty, [function_type]);
    g.production(ty, [constructor_type]);
    g.production(ty, [leading_union]);
    g.production(ty, [leading_intersection]);
    g.production(ty, [conditional_type]);
    g.production(
        conditional_type,
        [union, kextends, union, question, ty, colon, ty],
    );
    g.production(leading_union, [type_union, union]);
    g.production(leading_intersection, [type_intersection, intersection]);
    g.production(function_type, [lp, params, rp, arrow, ty]);
    g.production(
        function_type,
        [generic_parameters, lp, params, rp, arrow, ty],
    );
    g.production(constructor_type, [knew, lp, params, rp, arrow, ty]);
    g.production(union, [intersection]);
    g.production(union, [union, type_union, intersection]);
    g.production(union, [union, type_union, readonly_union_member]);
    g.production(readonly_union_member, [readonly_type]);
    g.production(readonly_type, [kreadonly, type_postfix]);
    g.production(intersection, [type_postfix]);
    g.production(intersection, [keyof_type]);
    g.production(intersection, [infer_type]);
    g.production(
        intersection,
        [intersection, type_intersection, type_postfix],
    );
    g.production(intersection, [intersection, type_intersection, keyof_type]);
    g.production(intersection, [intersection, type_intersection, infer_type]);
    // Ungrouped infer types cannot own array, index, generic, or qualified suffixes.
    g.production(infer_type, [infer_token, type_identifier]);
    // Postfix suffixes belong to the operand, not the keyof result.
    g.production(keyof_type, [kkeyof, type_postfix]);
    g.production(keyof_type, [kkeyof, keyof_type]);
    g.production(type_postfix, [type_atom]);
    // Grouped type queries allow array and index suffixes, but not generic suffixes.
    g.production(type_postfix, [parenthesized_type_query]);
    g.production(parenthesized_type_query, [lp, typeof_type_query, rp]);
    g.production(typeof_type_query, [ktypeof, qualified_name]);
    g.production(type_postfix, [type_postfix, ls, rs]);
    g.production(type_atom, [type_atom, type_arguments]);
    g.production(type_arguments, [lt, type_list, gt]);
    g.production(generic_parameters, [lt, generic_parameter_list, gt]);
    g.production(
        generic_parameters,
        [lt, trailing_generic_parameter_list, gt],
    );
    g.production(generic_parameter_list, [generic_parameter]);
    g.production(
        generic_parameter_list,
        [generic_parameter_list, comma, generic_parameter],
    );
    g.production(
        trailing_generic_parameter_list,
        [generic_parameter_list, comma],
    );
    g.production(generic_parameter, [identifier]);
    g.production(generic_parameter, [identifier, kextends, ty]);
    g.production(generic_parameter, [identifier, assign, ty]);
    g.production(generic_parameter, [identifier, kextends, ty, assign, ty]);
    g.production(type_list, [ty]);
    g.production(type_list, [type_list, comma, ty]);
    g.production(type_atom, [template_literal_type]);
    g.production(
        template_literal_type,
        [template_quote, template_type_parts, template_quote],
    );
    g.production(template_type_parts, []);
    for token in [
        template_text,
        template_dollar,
        template_escape,
        template_type_substitution,
    ] {
        g.production(template_type_parts, [template_type_parts, token]);
    }
    g.production(template_type_substitution, [template_open, ty, rb]);
    g.production(type_atom, [tuple_type]);
    g.production(tuple_type, [ls, rs]);
    g.production(tuple_type, [ls, tuple_elements, rs]);
    g.production(tuple_type, [ls, trailing_tuple_elements, rs]);
    g.production(tuple_elements, [tuple_element]);
    g.production(tuple_elements, [tuple_elements, comma, tuple_element]);
    g.production(trailing_tuple_elements, [tuple_elements, comma]);
    g.production(tuple_element, [ty]);
    g.production(tuple_element, [named_tuple_element]);
    g.production(tuple_element, [optional_tuple_type]);
    g.production(tuple_element, [rest_tuple_type]);
    g.production(named_tuple_element, [identifier_name, colon, ty]);
    // A bare union, intersection, or function before ? has a different native AST.
    g.production(optional_tuple_type, [type_postfix, question]);
    g.production(rest_tuple_type, [dot, dot, dot, ty]);
    for token in [ktrue, kfalse, knull, string, number] {
        g.production(type_atom, [token]);
    }
    g.production(type_atom, [minus, number]);
    g.production(type_postfix, [type_postfix, ls, ty, rs]);
    // Keep all three name levels, but exclude leading contextual keyof and infer.
    g.production(type_atom, [type_qualified_name]);
    g.production(type_qualified_name, [type_identifier_name]);
    g.production(type_qualified_name, [type_qualified_name, dot, identifier]);
    g.production(
        type_qualified_name,
        [type_qualified_name, dot, void_type_identifier],
    );
    g.production(
        type_qualified_name,
        [type_qualified_name, dot, property_keyword_identifier],
    );
    g.production(type_identifier_name, [type_identifier]);
    for token in [kof, ktype, kmeta, kfrom] {
        g.production(type_identifier_name, [token]);
    }
    for token in [
        identifier_token,
        asserts_token,
        kget,
        kset,
        koverride,
        satisfies_token,
    ] {
        g.production(type_identifier, [token]);
    }
    // Retain the qualified-name and identifier wrapper levels for the void type.
    g.production(type_atom, [void_type_qualified_name]);
    g.production(void_type_qualified_name, [void_type_identifier_name]);
    g.production(void_type_identifier_name, [void_type_identifier]);
    g.production(void_type_identifier, [kvoid]);
    g.production(type_atom, [ktypeof, qualified_name]);
    g.production(type_atom, [lb, members, rb]);
    g.production(type_atom, [mapped_type]);
    g.production(
        mapped_type,
        [lb, mapped_type_member, mapped_type_terminator, rb],
    );
    g.production(
        mapped_type_member,
        [
            ls,
            identifier_name,
            kin,
            ty,
            rs,
            mapped_type_optional,
            colon,
            ty,
        ],
    );
    g.production(mapped_type_optional, []);
    g.production(mapped_type_optional, [question]);
    g.production(mapped_type_terminator, []);
    g.production(mapped_type_terminator, [semi]);
    g.production(type_atom, [parenthesized_type]);
    g.production(parenthesized_type, [lp, parenthesized_union, rp]);
    g.production(parenthesized_type, [lp, leading_union, rp]);
    g.production(parenthesized_type, [lp, function_type, rp]);
    g.production(
        parenthesized_type,
        [lp, parenthesized_nontrivial_intersection, rp],
    );
    g.production(parenthesized_type, [lp, kkeyof, typeof_type_query, rp]);
    // The existing intersection rule already handles every earlier member.
    g.production(
        parenthesized_nontrivial_intersection,
        [intersection, type_intersection, type_postfix],
    );
    g.production(
        parenthesized_nontrivial_intersection,
        [intersection, type_intersection, keyof_type],
    );
    g.production(type_predicate, [identifier_name, kis, ty]);
    g.production(
        assertion_predicate,
        [asserts_token, assertion_parameter_name],
    );
    g.production(
        assertion_predicate,
        [asserts_token, assertion_type_predicate],
    );
    g.production(
        assertion_type_predicate,
        [assertion_parameter_name, kis, ty],
    );
    g.production(assertion_parameter_name, [assertion_parameter_identifier]);
    g.production(assertion_parameter_identifier, [assertion_parameter_token]);
    g.production(assertion_parameter_identifier, [satisfies_token]);
    g.production(
        parenthesized_union,
        [intersection, type_union, intersection],
    );
    g.production(
        parenthesized_union,
        [parenthesized_union, type_union, intersection],
    );
    g.production(interface, [kinterface, identifier, lb, members, rb]);
    g.production(
        interface,
        [kinterface, identifier, kextends, type_list, lb, members, rb],
    );
    g.production(
        interface,
        [kinterface, identifier, generic_parameters, lb, members, rb],
    );
    g.production(
        interface,
        [
            kinterface,
            identifier,
            generic_parameters,
            kextends,
            type_list,
            lb,
            members,
            rb,
        ],
    );
    g.production(members, []);
    g.production(members, [member_list]);
    g.production(members, [member_list, final_member]);
    g.production(members, [final_member]);
    g.production(member_list, [member]);
    g.production(member_list, [member_list, member]);
    g.production(member, [index_signature]);
    g.production(
        index_signature,
        [ls, identifier_name, colon, ty, rs, colon, ty, semi],
    );
    g.production(final_member, [final_index_signature]);
    g.production(
        final_index_signature,
        [ls, identifier_name, colon, ty, rs, colon, ty],
    );
    // A qualified key shares identifier_name with index and mapped signatures until the dot.
    // Keep every expression level and the bare base's primary and postfix levels.
    g.production(computed_type_property, [ls, computed_type_expr, rs]);
    for (lhs, child) in [
        (computed_type_expr, computed_type_assignment),
        (computed_type_assignment, computed_type_or),
        (computed_type_or, computed_type_and),
        (computed_type_and, computed_type_equality),
        (computed_type_equality, computed_type_compare),
        (computed_type_compare, computed_type_relational),
        (computed_type_relational, computed_type_additive),
        (computed_type_additive, computed_type_multiply),
        (computed_type_multiply, computed_type_unary),
        (computed_type_unary, computed_type_postfix),
        (computed_type_base_postfix, computed_type_primary),
        (computed_type_primary, identifier_name),
    ] {
        g.production(lhs, [child]);
    }
    g.production(
        computed_type_postfix,
        [computed_type_base_postfix, dot, property_name],
    );
    g.production(
        computed_type_postfix,
        [computed_type_postfix, dot, property_name],
    );
    for (lhs, ending) in [
        (member, vec![semi]),
        (member, vec![comma]),
        (final_member, vec![]),
    ] {
        for optional in [false, true] {
            let mut rhs = vec![computed_type_property];
            if optional {
                rhs.push(question);
            }
            rhs.extend_from_slice(&[colon, ty]);
            rhs.extend_from_slice(&ending);
            g.production(lhs, rhs);
        }
    }
    g.production(member, [identifier_name, opttype, semi]);
    g.production(member, [kstatic, colon, ty, semi]);
    g.production(member, [identifier_name, question, opttype, semi]);
    g.production(final_member, [identifier_name, colon, ty]);
    g.production(final_member, [identifier_name, question, colon, ty]);
    g.production(member, [identifier_name, opttype, comma]);
    g.production(member, [identifier_name, question, opttype, comma]);
    g.production(member, [kreadonly, identifier_name, opttype, semi]);
    g.production(
        member,
        [kreadonly, identifier_name, question, opttype, semi],
    );
    // Quoted names apply only to type members. Value and class names keep their old routes.
    g.production(member, [string, opttype, semi]);
    g.production(member, [string, question, opttype, semi]);
    g.production(member, [string, opttype, comma]);
    g.production(member, [string, question, opttype, comma]);
    g.production(final_member, [string, colon, ty]);
    g.production(final_member, [string, question, colon, ty]);
    g.production(member, [kreadonly, string, opttype, semi]);
    g.production(member, [kreadonly, string, question, opttype, semi]);
    g.production(member, [method_signature]);
    g.production(final_member, [final_method_signature]);
    g.production(member, [call_signature]);
    g.production(final_member, [final_call_signature]);
    g.production(call_signature, [lp, runtime_params, rp, optreturn, semi]);
    g.production(final_call_signature, [lp, runtime_params, rp, optreturn]);
    g.production(
        call_signature,
        [generic_parameters, lp, runtime_params, rp, optreturn, semi],
    );
    g.production(
        final_call_signature,
        [generic_parameters, lp, runtime_params, rp, optreturn],
    );
    g.production(member, [construct_signature]);
    g.production(final_member, [final_construct_signature]);
    g.production(
        construct_signature,
        [knew, lp, runtime_params, rp, optreturn, semi],
    );
    g.production(
        final_construct_signature,
        [knew, lp, runtime_params, rp, optreturn],
    );
    for name in [
        ktry,
        kcatch,
        kfinally,
        void_type_identifier_name,
        property_keyword_identifier_name,
    ] {
        g.production(
            method_signature,
            [name, lp, runtime_params, rp, optreturn, semi],
        );
        g.production(
            final_method_signature,
            [name, lp, runtime_params, rp, optreturn],
        );
        g.production(member, [name, opttype, semi]);
        g.production(member, [name, opttype, comma]);
        g.production(final_member, [name, colon, ty]);
    }
    g.production(
        method_signature,
        [identifier_name, lp, runtime_params, rp, optreturn, semi],
    );
    g.production(
        final_method_signature,
        [identifier_name, lp, runtime_params, rp, optreturn],
    );
    g.production(
        method_signature,
        [
            identifier_name,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            semi,
        ],
    );
    g.production(
        final_method_signature,
        [
            identifier_name,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
        ],
    );
    g.production(
        final_method_signature,
        [identifier_name, question, lp, runtime_params, rp, optreturn],
    );
    g.production(
        method_signature,
        [
            identifier_name,
            question,
            lp,
            runtime_params,
            rp,
            optreturn,
            semi,
        ],
    );
    g.production(member, [void_type_identifier_name, question, opttype, semi]);
    g.production(
        member,
        [void_type_identifier_name, question, opttype, comma],
    );
    g.production(
        final_member,
        [void_type_identifier_name, question, colon, ty],
    );
    g.production(
        member,
        [kreadonly, void_type_identifier_name, opttype, semi],
    );
    g.production(
        member,
        [
            kreadonly,
            void_type_identifier_name,
            question,
            opttype,
            semi,
        ],
    );
    g.production(
        method_signature,
        [
            void_type_identifier_name,
            question,
            lp,
            runtime_params,
            rp,
            optreturn,
            semi,
        ],
    );
    g.production(
        final_method_signature,
        [
            void_type_identifier_name,
            question,
            lp,
            runtime_params,
            rp,
            optreturn,
        ],
    );
    for (lhs, rhs) in [
        (member, &[question, opttype, semi][..]),
        (member, &[question, opttype, comma][..]),
        (final_member, &[question, colon, ty][..]),
        (
            method_signature,
            &[question, lp, runtime_params, rp, optreturn, semi][..],
        ),
        (
            final_method_signature,
            &[question, lp, runtime_params, rp, optreturn][..],
        ),
    ] {
        g.production(
            lhs,
            std::iter::once(property_keyword_identifier_name).chain(rhs.iter().copied()),
        );
    }
    g.production(
        member,
        [kreadonly, property_keyword_identifier_name, opttype, semi],
    );
    g.production(
        member,
        [
            kreadonly,
            property_keyword_identifier_name,
            question,
            opttype,
            semi,
        ],
    );
    g.production(alias, [ktype, identifier, assign, ty, semi]);
    g.production(enumeration, [kenum, identifier_name, lb, enum_members, rb]);
    g.production(enum_members, []);
    g.production(enum_members, [enum_member_list]);
    g.production(enum_members, [enum_member_list, comma]);
    g.production(enum_member_list, [enum_member]);
    g.production(enum_member_list, [enum_member_list, comma, enum_member]);
    for name in [property_name, string] {
        g.production(enum_member, [name]);
        g.production(enum_member, [name, assign, assignment_expr]);
    }
    g.production(
        alias,
        [ktype, identifier, generic_parameters, assign, ty, semi],
    );
    g.production(
        class,
        [
            class_modifiers,
            kclass,
            identifier,
            class_extends,
            implements_list,
            lb,
            class_members,
            rb,
        ],
    );
    g.production(
        class,
        [
            class_modifiers,
            kclass,
            identifier,
            generic_parameters,
            class_extends,
            implements_list,
            lb,
            class_members,
            rb,
        ],
    );
    g.production(class_expression, [kclass, lb, class_members, rb]);
    g.production(
        class_expression,
        [kclass, identifier, lb, class_members, rb],
    );
    g.production(
        class_expression,
        [kclass, class_expression_extends, lb, class_members, rb],
    );
    g.production(
        class_expression,
        [
            kclass,
            identifier,
            class_expression_extends,
            lb,
            class_members,
            rb,
        ],
    );
    g.production(
        class_expression,
        [kclass, class_expression_implements, lb, class_members, rb],
    );
    g.production(
        class_expression,
        [
            kclass,
            identifier,
            class_expression_implements,
            lb,
            class_members,
            rb,
        ],
    );
    g.production(
        class_expression,
        [
            kclass,
            class_expression_extends,
            class_expression_implements,
            lb,
            class_members,
            rb,
        ],
    );
    g.production(
        class_expression,
        [
            kclass,
            identifier,
            class_expression_extends,
            class_expression_implements,
            lb,
            class_members,
            rb,
        ],
    );
    g.production(decorators, [decorator]);
    g.production(decorators, [decorators, decorator]);
    g.production(decorator, [decorator_mark, qualified_name]);
    g.production(decorator, [decorator_mark, qualified_name, args]);
    g.production(qualified_name, [identifier_name]);
    g.production(qualified_name, [qualified_name, dot, identifier]);
    g.production(qualified_name, [qualified_name, dot, void_type_identifier]);
    g.production(
        qualified_name,
        [qualified_name, dot, property_keyword_identifier],
    );
    // Require an index before any tails; keep the old qualified-name routes disjoint.
    g.production(indexed_constructor_target, [qualified_name, ls, expr, rs]);
    g.production(
        indexed_constructor_target,
        [indexed_constructor_target, ls, expr, rs],
    );
    g.production(
        indexed_constructor_target,
        [indexed_constructor_target, dot, property_name],
    );
    g.production(type_assertion, [type_qualified_name]);
    g.production(type_assertion, [void_type_qualified_name]);
    g.production(type_assertion, [type_qualified_name, type_arguments]);
    g.production(type_assertion, [ktypeof, qualified_name]);
    g.production(type_assertion, [tuple_type]);
    g.production(type_assertion, [parenthesized_type, ls, rs]);
    g.production(type_assertion, [parenthesized_type, ls, ty, rs]);
    g.production(type_assertion, [type_assertion, ls, rs]);
    g.production(type_assertion, [type_assertion, ls, ty, rs]);
    g.production(type_assertion, [lb, members, rb]);
    g.production(type_assertion, [kconst]);
    g.production(type_assertion, [string]);
    // Match the named assertion-member level without allowing suffixes outside keyof.
    g.production(keyof_type_assertion, [keyof_type]);
    g.production(assertion_intersection, [type_assertion]);
    g.production(assertion_intersection, [keyof_type_assertion]);
    g.production(
        assertion_intersection,
        [assertion_intersection, type_intersection, type_assertion],
    );
    g.production(
        assertion_intersection,
        [
            assertion_intersection,
            type_intersection,
            keyof_type_assertion,
        ],
    );
    g.production(
        assertion_union,
        [assertion_intersection, type_union, assertion_intersection],
    );
    g.production(
        assertion_union,
        [assertion_union, type_union, assertion_intersection],
    );
    g.production(assertion_target, [assertion_intersection]);
    g.production(assertion_target, [assertion_union]);
    g.production(
        conditional_type_assertion,
        [
            assertion_intersection,
            kextends,
            union,
            question,
            ty,
            colon,
            ty,
        ],
    );
    g.production(assertion_target, [conditional_type_assertion]);
    g.production(
        leading_assertion_union,
        [type_union, assertion_intersection],
    );
    g.production(leading_assertion_union, [type_union, assertion_union]);
    g.production(
        leading_assertion_intersection,
        [type_intersection, assertion_intersection],
    );
    g.production(assertion_target, [leading_assertion_union]);
    g.production(assertion_target, [leading_assertion_intersection]);
    // Keep assertion levels without making a function an intersection member.
    g.production(function_type_assertion, [function_type]);
    g.production(function_assertion_intersection, [function_type_assertion]);
    g.production(assertion_target, [function_assertion_intersection]);
    g.production(class_modifiers, []);
    g.production(class_modifiers, [class_modifiers, kabstract]);
    g.production(class_extends, []);
    g.production(class_extends, [kextends, ty]);
    g.production(class_extends, [kextends, type_qualified_name, args]);
    // Keep the heritage level without duplicating the existing bare class expressions.
    g.production(class_expression_extends, [kextends, ty]);
    g.production(
        class_expression_extends,
        [kextends, type_qualified_name, args],
    );
    g.production(implements_list, []);
    g.production(implements_list, [kimplements, type_list]);
    // Match the implements level without duplicating nullable class-expression routes.
    g.production(class_expression_implements, [kimplements, type_list]);
    g.production(class_members, []);
    g.production(class_members, [class_members, class_member]);
    // Match the unnamed identifier level only for new contextual field names.
    for token in [ktype, kof, kfrom, kmeta] {
        g.production(contextual_field_identifier, [token]);
    }
    for name in [computed_property, contextual_field_identifier] {
        for prefix in [vec![member_modifiers], vec![decorators, member_modifiers]] {
            for suffix in [
                &[colon, ty, semi][..],
                &[colon, ty, assign, expr, semi][..],
                &[question, colon, ty, semi][..],
                &[question, colon, ty, assign, expr, semi][..],
                &[assign, expr, semi][..],
            ] {
                let mut rhs = prefix.clone();
                rhs.push(name);
                rhs.extend_from_slice(suffix);
                g.production(class_member, rhs);
            }
        }
        g.production(
            class_member,
            [kdeclare, member_modifiers, name, colon, ty, semi],
        );
    }
    // Keep the field-name level without adding async to general identifiers or methods.
    g.production(async_field_identifier, [kasync]);
    for prefix in [vec![member_modifiers], vec![decorators, member_modifiers]] {
        for suffix in [
            &[colon, ty, semi][..],
            &[colon, ty, assign, expr, semi][..],
            &[question, colon, ty, semi][..],
            &[assign, expr, semi][..],
        ] {
            let mut rhs = prefix.clone();
            rhs.push(async_field_identifier);
            rhs.extend_from_slice(suffix);
            g.production(class_member, rhs);
        }
    }
    g.production(
        class_member,
        [
            kdeclare,
            member_modifiers,
            async_field_identifier,
            colon,
            ty,
            semi,
        ],
    );
    for prefix in [vec![member_modifiers], vec![decorators, member_modifiers]] {
        for name in [
            identifier,
            async_field_identifier,
            void_type_identifier,
            property_keyword_identifier,
        ] {
            let mut rhs = prefix.clone();
            rhs.extend_from_slice(&[name, question, colon, ty, assign, expr, semi]);
            g.production(class_member, rhs);
        }
        for name in [
            identifier,
            void_type_identifier,
            property_keyword_identifier,
        ] {
            for generic in [false, true] {
                let mut rhs = prefix.clone();
                rhs.extend_from_slice(&[kasync, name]);
                if generic {
                    rhs.push(generic_parameters);
                }
                rhs.extend_from_slice(&[lp, runtime_params, rp, optreturn, semi]);
                g.production(class_member, rhs);
            }
        }
    }
    for accessor in [get_accessor, set_accessor] {
        g.production(class_member, [member_modifiers, accessor]);
        g.production(class_member, [decorators, member_modifiers, accessor]);
    }
    g.production(get_accessor, [kget, property_name, lp, rp, opttype, block]);
    g.production(
        set_accessor,
        [kset, property_name, lp, setter_parameter, rp, block],
    );
    g.production(
        set_accessor,
        [kset, property_name, lp, setter_parameter, comma, rp, block],
    );
    g.production(setter_parameter, [binding_pattern, opttype, optinit]);
    for name in [
        ktry,
        kcatch,
        kfinally,
        void_type_identifier,
        property_keyword_identifier,
    ] {
        g.production(
            class_member,
            [
                member_modifiers,
                name,
                lp,
                runtime_params,
                rp,
                optreturn,
                block,
            ],
        );
        g.production(
            class_member,
            [
                decorators,
                member_modifiers,
                name,
                lp,
                runtime_params,
                rp,
                optreturn,
                block,
            ],
        );
    }
    g.production(
        class_member,
        [
            member_modifiers,
            computed_property,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            computed_property,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(class_member, [member_modifiers, identifier, semi]);
    g.production(
        class_member,
        [decorators, member_modifiers, identifier, semi],
    );
    g.production(
        class_member,
        [member_modifiers, identifier, colon, ty, semi],
    );
    g.production(
        class_member,
        [kdeclare, member_modifiers, identifier, colon, ty, semi],
    );
    g.production(
        class_member,
        [
            decorators,
            kdeclare,
            member_modifiers,
            identifier,
            colon,
            ty,
            semi,
        ],
    );
    g.production(
        class_member,
        [member_modifiers, identifier, colon, ty, assign, expr, semi],
    );
    g.production(
        class_member,
        [decorators, member_modifiers, identifier, colon, ty, semi],
    );
    g.production(
        class_member,
        [member_modifiers, identifier, question, colon, ty, semi],
    );
    g.production(
        class_member,
        [
            member_modifiers,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            semi,
        ],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            identifier,
            question,
            colon,
            ty,
            semi,
        ],
    );
    g.production(
        class_member,
        [
            member_modifiers,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [
            member_modifiers,
            kasync,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [
            member_modifiers,
            kasync,
            kcatch,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            kasync,
            identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [member_modifiers, identifier, assign, expr, semi],
    );
    g.production(
        class_member,
        [member_modifiers, identifier, not, colon, ty, semi],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            identifier,
            not,
            colon,
            ty,
            semi,
        ],
    );
    g.production(
        class_member,
        [
            member_modifiers,
            identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            semi,
        ],
    );
    g.production(
        class_member,
        [
            member_modifiers,
            identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [decorators, member_modifiers, identifier, assign, expr, semi],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            identifier,
            colon,
            ty,
            assign,
            expr,
            semi,
        ],
    );
    g.production(
        class_member,
        [
            member_modifiers,
            kasync,
            identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    g.production(
        class_member,
        [
            decorators,
            member_modifiers,
            kasync,
            identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ],
    );
    // Keep the original class-member name levels for reserved property names.
    for rhs in [
        &[member_modifiers, void_type_identifier, colon, ty, semi][..],
        &[
            kdeclare,
            member_modifiers,
            void_type_identifier,
            colon,
            ty,
            semi,
        ][..],
        &[
            member_modifiers,
            void_type_identifier,
            colon,
            ty,
            assign,
            expr,
            semi,
        ][..],
        &[
            decorators,
            member_modifiers,
            void_type_identifier,
            colon,
            ty,
            semi,
        ][..],
        &[
            member_modifiers,
            void_type_identifier,
            question,
            colon,
            ty,
            semi,
        ][..],
        &[
            member_modifiers,
            void_type_identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            semi,
        ][..],
        &[
            decorators,
            member_modifiers,
            void_type_identifier,
            question,
            colon,
            ty,
            semi,
        ][..],
        &[
            member_modifiers,
            kasync,
            void_type_identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ][..],
        &[
            decorators,
            member_modifiers,
            kasync,
            void_type_identifier,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ][..],
        &[member_modifiers, void_type_identifier, assign, expr, semi][..],
        &[member_modifiers, void_type_identifier, not, colon, ty, semi][..],
        &[
            member_modifiers,
            void_type_identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ][..],
        &[
            decorators,
            member_modifiers,
            void_type_identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ][..],
        &[
            decorators,
            member_modifiers,
            void_type_identifier,
            assign,
            expr,
            semi,
        ][..],
        &[
            decorators,
            member_modifiers,
            void_type_identifier,
            colon,
            ty,
            assign,
            expr,
            semi,
        ][..],
        &[
            member_modifiers,
            kasync,
            void_type_identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ][..],
        &[
            decorators,
            member_modifiers,
            kasync,
            void_type_identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            block,
        ][..],
    ] {
        g.production(class_member, rhs.iter().copied());
        g.production(
            class_member,
            rhs.iter().copied().map(|symbol| {
                if symbol == void_type_identifier {
                    property_keyword_identifier
                } else {
                    symbol
                }
            }),
        );
    }
    g.production(
        class_member,
        [
            member_modifiers,
            property_keyword_identifier,
            generic_parameters,
            lp,
            runtime_params,
            rp,
            optreturn,
            semi,
        ],
    );
    g.production(member_modifiers, []);
    for modifier in [
        kpublic, kprivate, kprotected, kstatic, kreadonly, kabstract, koverride,
    ] {
        g.production(member_modifiers, [member_modifiers, modifier]);
    }
    g.production(expr, [assignment_expr]);
    g.production(assignment_expr, [logical_or]);
    g.production(assignment_expr, [nullish]);
    g.production(assignment_expr, [conditional]);
    g.production(
        conditional,
        [logical_or, question, expr, colon, assignment_expr],
    );
    g.production(
        conditional,
        [nullish, question, expr, colon, assignment_expr],
    );
    g.production(nullish, [equality, coalesce, equality]);
    g.production(nullish, [nullish, coalesce, equality]);
    g.production(assignment_expr, [postfix, assign, assignment_expr]);
    g.production(
        assignment_expr,
        [postfix, compound_assignment, assignment_expr],
    );
    g.production(assignment_expr, [arrow_function]);
    g.production(arrow_function, [identifier_name, arrow, arrow_body]);
    g.production(arrow_function, [kasync, identifier_name, arrow, arrow_body]);
    g.production(arrow_function, [parenthesized_name, arrow, arrow_body]);
    g.production(arrow_function, [parenthesized_default, arrow, arrow_body]);
    g.production(
        arrow_function,
        [parenthesized_object_candidate, arrow, arrow_body],
    );
    g.production(
        arrow_function,
        [kasync, parenthesized_default, optreturn, arrow, arrow_body],
    );
    g.production(
        arrow_function,
        [
            kasync,
            parenthesized_object_candidate,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            lp,
            candidate_expr,
            comma,
            candidate_expr_list,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            kasync,
            lp,
            candidate_expr,
            comma,
            candidate_expr_list,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            lp,
            untyped_rest_arrow_param,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            kasync,
            lp,
            untyped_rest_arrow_param,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            lp,
            bare_assignment,
            comma,
            untyped_arrow_tail,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [lp, typed_arrow_params, rp, optreturn, arrow, arrow_body],
    );
    g.production(
        arrow_function,
        [
            lp,
            typed_object_arrow_parameter,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            kasync,
            lp,
            bare_assignment,
            comma,
            untyped_arrow_tail,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            generic_parameters,
            lp,
            typed_arrow_params,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            kasync,
            generic_parameters,
            lp,
            typed_arrow_params,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            lp,
            bare_name,
            comma,
            untyped_arrow_tail,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            kasync,
            lp,
            identifier_name,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            kasync,
            lp,
            identifier_name,
            comma,
            untyped_arrow_tail,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            kasync,
            lp,
            typed_arrow_params,
            rp,
            optreturn,
            arrow,
            arrow_body,
        ],
    );
    g.production(arrow_function, [lp, rp, optreturn, arrow, arrow_body]);
    g.production(
        arrow_function,
        [kasync, lp, rp, optreturn, arrow, arrow_body],
    );
    g.production(statement_expr, [statement_assignment]);
    g.production(statement_assignment, [statement_logical_or]);
    g.production(statement_assignment, [statement_nullish]);
    g.production(statement_assignment, [statement_conditional]);
    g.production(
        statement_conditional,
        [statement_logical_or, question, expr, colon, assignment_expr],
    );
    g.production(
        statement_conditional,
        [statement_nullish, question, expr, colon, assignment_expr],
    );
    g.production(statement_nullish, [statement_equality, coalesce, equality]);
    g.production(statement_nullish, [statement_nullish, coalesce, equality]);
    g.production(
        statement_assignment,
        [statement_postfix, assign, assignment_expr],
    );
    g.production(
        statement_assignment,
        [statement_postfix, compound_assignment, assignment_expr],
    );
    g.production(statement_assignment, [arrow_function]);
    g.production(statement_logical_or, [statement_logical_and]);
    g.production(
        statement_logical_or,
        [statement_logical_or, or, logical_and],
    );
    g.production(statement_logical_and, [statement_equality]);
    g.production(statement_logical_and, [statement_bitwise_or]);
    g.production(
        statement_bitwise_or,
        [statement_relational, type_union, relational],
    );
    g.production(
        statement_bitwise_or,
        [statement_bitwise_or, type_union, relational],
    );
    g.production(
        statement_logical_and,
        [statement_logical_and, and, equality],
    );
    g.production(
        statement_logical_and,
        [statement_logical_and, and, bitwise_or],
    );
    g.production(statement_equality, [statement_compare]);
    for t in [eq, neq, strict_eq, strict_neq] {
        g.production(statement_equality, [statement_equality, t, compare]);
    }
    g.production(statement_compare, [statement_relational]);
    if typescript {
        g.production(statement_compare, [statement_asserted_compare]);
    }
    g.production(statement_relational, [statement_additive]);
    for t in [lt, lte, gt, gte, kin, kinstanceof] {
        g.production(statement_relational, [statement_relational, t, additive]);
    }
    if typescript {
        g.production(
            statement_asserted_compare,
            [statement_relational, as_token, assertion_target],
        );
        g.production(
            statement_asserted_compare,
            [statement_asserted_compare, as_token, assertion_target],
        );
        g.production(
            statement_satisfies_expression,
            [statement_asserted_compare, satisfies_token, ty],
        );
        g.production(statement_asserted_compare, [statement_satisfies_expression]);
    } else {
        g.production(statement_asserted_compare, [statement_relational]);
        g.production(statement_satisfies_expression, [statement_asserted_compare]);
    }
    g.production(statement_additive, [statement_multiply]);
    for t in [plus, minus] {
        g.production(statement_additive, [statement_additive, t, multiply]);
    }
    g.production(statement_multiply, [statement_unary]);
    for t in [star, slash, percent] {
        g.production(statement_multiply, [statement_multiply, t, unary]);
    }
    g.production(statement_unary, [statement_postfix]);
    for t in [not, plus, minus, inc, dec, kawait, ktypeof, kvoid, kdelete] {
        g.production(statement_unary, [t, unary]);
    }
    g.production(statement_postfix, [statement_primary]);
    g.production(statement_postfix, [statement_postfix, dot, property_name]);
    g.production(statement_postfix, [statement_postfix, qdot, property_name]);
    g.production(statement_postfix, [statement_postfix, qdot, args]);
    g.production(statement_postfix, [statement_postfix, qdot, ls, expr, rs]);
    g.production(statement_postfix, [statement_postfix, ls, expr, rs]);
    g.production(statement_postfix, [statement_call]);
    g.production(statement_call, [statement_postfix, args]);
    g.production(statement_postfix, [statement_postfix, inc]);
    g.production(statement_postfix, [statement_postfix, dec]);
    g.production(statement_postfix, [statement_non_null]);
    g.production(statement_non_null, [statement_postfix, not]);
    // These counterparts retain one postfix level but exclude a direct update ending.
    g.production(statement_taggable_postfix, [statement_primary]);
    g.production(
        statement_taggable_postfix,
        [statement_postfix, dot, property_name],
    );
    g.production(
        statement_taggable_postfix,
        [statement_postfix, qdot, property_name],
    );
    g.production(statement_taggable_postfix, [statement_postfix, qdot, args]);
    g.production(
        statement_taggable_postfix,
        [statement_postfix, qdot, ls, expr, rs],
    );
    g.production(
        statement_taggable_postfix,
        [statement_postfix, ls, expr, rs],
    );
    g.production(statement_taggable_postfix, [statement_call]);
    g.production(statement_taggable_postfix, [statement_non_null]);
    g.production(statement_taggable_postfix, [statement_tagged_template]);
    g.production(
        statement_tagged_template,
        [statement_taggable_postfix, template_string],
    );
    g.production(statement_postfix, [statement_tagged_template]);
    g.production(import_meta, [kimport, dot, kmeta]);
    g.production(statement_primary, [import_meta]);
    g.production(statement_primary, [identifier_name]);
    g.production(statement_primary, [number]);
    g.production(statement_primary, [string]);
    g.production(statement_primary, [template_string]);
    g.production(statement_primary, [regular_expression]);
    g.production(statement_primary, [dynamic_import]);
    g.production(statement_primary, [ktrue]);
    g.production(statement_primary, [kfalse]);
    g.production(statement_primary, [knull]);
    g.production(statement_primary, [parenthesized_name]);
    g.production(statement_primary, [parenthesized_default]);
    g.production(statement_primary, [parenthesized_object_candidate]);
    g.production(statement_primary, [lp, nonbare_assignment, rp]);
    g.production(statement_primary, [parenthesized_sequence]);
    g.production(statement_primary, [candidate_array]);
    g.production(statement_primary, [noncandidate_array]);
    g.production(statement_primary, [knew, qualified_name, args]);
    g.production(
        statement_primary,
        [knew, qualified_name, type_arguments, args],
    );
    g.production(statement_primary, [knew, indexed_constructor_target, args]);
    g.production(statement_primary, [knew, lp, nonbare_assignment, rp, args]);
    g.production(logical_or, [logical_and]);
    g.production(logical_or, [logical_or, or, logical_and]);
    g.production(logical_and, [equality]);
    g.production(logical_and, [bitwise_or]);
    g.production(bitwise_or, [relational, type_union, relational]);
    g.production(bitwise_or, [bitwise_or, type_union, relational]);
    g.production(logical_and, [logical_and, and, equality]);
    g.production(logical_and, [logical_and, and, bitwise_or]);
    g.production(equality, [compare]);
    for t in [eq, neq, strict_eq, strict_neq] {
        g.production(equality, [equality, t, compare]);
    }
    g.production(compare, [relational]);
    g.production(compare, [asserted_compare]);
    for t in [lt, lte, gt, gte, kin, kinstanceof] {
        g.production(relational, [relational, t, additive]);
    }
    g.production(relational, [additive]);
    g.production(asserted_compare, [relational, as_token, assertion_target]);
    g.production(
        asserted_compare,
        [asserted_compare, as_token, assertion_target],
    );
    g.production(satisfies_expression, [relational, satisfies_token, ty]);
    g.production(
        satisfies_expression,
        [asserted_compare, satisfies_token, ty],
    );
    g.production(asserted_compare, [satisfies_expression]);
    g.production(additive, [multiply]);
    for t in [plus, minus] {
        g.production(additive, [additive, t, multiply]);
    }
    g.production(multiply, [unary]);
    for t in [star, slash, percent] {
        g.production(multiply, [multiply, t, unary]);
    }
    g.production(unary, [postfix]);
    for t in [not, plus, minus, inc, dec, kawait, ktypeof, kvoid, kdelete] {
        g.production(unary, [t, unary]);
    }
    g.production(postfix, [primary]);
    g.production(postfix, [postfix, dot, property_name]);
    g.production(postfix, [postfix, qdot, property_name]);
    g.production(postfix, [postfix, qdot, args]);
    g.production(postfix, [postfix, qdot, ls, expr, rs]);
    g.production(postfix, [postfix, ls, expr, rs]);
    g.production(postfix, [call]);
    g.production(postfix, [postfix, inc]);
    g.production(postfix, [postfix, dec]);
    g.production(postfix, [non_null]);
    g.production(non_null, [postfix, not]);
    g.production(call, [postfix, args]);
    g.production(taggable_postfix, [primary]);
    g.production(taggable_postfix, [postfix, dot, property_name]);
    g.production(taggable_postfix, [postfix, qdot, property_name]);
    g.production(taggable_postfix, [postfix, qdot, args]);
    g.production(taggable_postfix, [postfix, qdot, ls, expr, rs]);
    g.production(taggable_postfix, [postfix, ls, expr, rs]);
    g.production(taggable_postfix, [call]);
    g.production(taggable_postfix, [non_null]);
    g.production(taggable_postfix, [tagged_template]);
    g.production(tagged_template, [taggable_postfix, template_string]);
    g.production(postfix, [tagged_template]);
    g.production(args, [lp, arglist, rp]);
    g.production(args, [lp, trailing_arglist, rp]);
    g.production(args, [lp, rp]);
    g.production(arglist, [argument]);
    g.production(arglist, [arglist, comma, argument]);
    g.production(trailing_arglist, [arglist, comma]);
    g.production(argument, [expr]);
    g.production(argument, [spread_element]);
    g.production(spread_element, [dot, dot, dot, assignment_expr]);
    g.production(primary, [identifier_name]);
    g.production(primary, [number]);
    g.production(primary, [string]);
    g.production(primary, [template_string]);
    g.production(primary, [regular_expression]);
    g.production(regular_expression, [regex_start, regex_body, regex_end]);
    g.production(
        regular_expression,
        [general_regex_start, regex_body, regex_end],
    );
    g.production(regex_body, []);
    g.production(regex_body, [regex_body, regex_item]);
    for node in [regex_character, regex_escape, regex_class] {
        g.production(regex_item, [node]);
    }
    g.production(regex_character, [regex_text]);
    g.production(regex_character, [regex_initial_text]);
    g.production(regex_escape, [regex_escape_token]);
    g.production(
        regex_class,
        [regex_class_start, regex_class_body, regex_class_end],
    );
    g.production(regex_class_body, []);
    g.production(regex_class_body, [regex_class_body, regex_class_item]);
    g.production(regex_class_item, [regex_class_character]);
    g.production(regex_class_item, [regex_class_escape]);
    g.production(regex_class_character, [regex_class_text]);
    g.production(regex_class_escape, [regex_class_escape_token]);
    g.production(
        template_string,
        [template_quote, template_parts, template_quote],
    );
    g.production(template_parts, []);
    for token in [
        template_text,
        template_dollar,
        template_escape,
        template_substitution,
    ] {
        g.production(template_parts, [template_parts, token]);
    }
    g.production(template_substitution, [template_open, expr, rb]);
    g.production(primary, [import_meta]);
    g.production(primary, [dynamic_import]);
    g.production(
        dynamic_import,
        [kimport, lp, assignment_expr, import_options, rp],
    );
    g.production(import_options, []);
    g.production(import_options, [comma]);
    g.production(import_options, [comma, assignment_expr]);
    g.production(import_options, [comma, assignment_expr, comma]);
    g.production(primary, [function_expression]);
    g.production(primary, [class_expression]);
    g.production(primary, [ktrue]);
    g.production(primary, [kfalse]);
    g.production(primary, [knull]);
    g.production(primary, [parenthesized_name]);
    g.production(primary, [parenthesized_default]);
    g.production(primary, [parenthesized_object_candidate]);
    g.production(primary, [lp, nonbare_assignment, rp]);
    g.production(primary, [candidate_array]);
    g.production(primary, [noncandidate_array]);
    g.production(primary, [object_literal]);
    g.production(object_literal, [candidate_object]);
    g.production(object_literal, [noncandidate_object]);
    g.production(object_list_line_trivia, []);
    if let Some(line_terminator) = line_terminator {
        g.production(
            object_list_line_trivia,
            [line_terminator, object_list_line_trivia],
        );
    }
    g.production(
        candidate_object,
        [lb, object_list_line_trivia, candidate_object_properties, rb],
    );
    g.production(
        noncandidate_object,
        [
            lb,
            object_list_line_trivia,
            noncandidate_object_properties,
            rb,
        ],
    );
    g.production(noncandidate_object, [lb, object_list_line_trivia, rb]);
    g.production(shorthand_property, [identifier_name]);
    g.production(
        candidate_object_properties,
        [shorthand_property, candidate_object_property_tail],
    );
    g.production(candidate_object_property_tail, [object_list_line_trivia]);
    g.production(
        candidate_object_property_tail,
        [object_list_line_trivia, comma, object_list_line_trivia],
    );
    g.production(
        candidate_object_property_tail,
        [
            object_list_line_trivia,
            comma,
            object_list_line_trivia,
            candidate_object_properties,
        ],
    );
    g.production(
        noncandidate_object_properties,
        [nonshorthand_property, object_property_tail],
    );
    g.production(
        noncandidate_object_properties,
        [
            shorthand_property,
            object_list_line_trivia,
            comma,
            object_list_line_trivia,
            noncandidate_object_properties,
        ],
    );
    g.production(object_property_tail, [object_list_line_trivia]);
    g.production(
        object_property_tail,
        [object_list_line_trivia, comma, object_list_line_trivia],
    );
    g.production(
        object_property_tail,
        [
            object_list_line_trivia,
            comma,
            object_list_line_trivia,
            object_property,
            object_property_tail,
        ],
    );
    g.production(object_property, [shorthand_property]);
    g.production(object_property, [nonshorthand_property]);
    g.production(nonshorthand_property, [identifier_name, colon, expr]);
    g.production(nonshorthand_property, [kstatic, colon, expr]);
    for name in [
        ktry,
        kcatch,
        kfinally,
        kasync,
        knew,
        void_type_identifier_name,
        property_keyword_identifier_name,
    ] {
        g.production(nonshorthand_property, [name, colon, expr]);
    }
    g.production(nonshorthand_property, [string, colon, expr]);
    g.production(nonshorthand_property, [number, colon, expr]);
    g.production(nonshorthand_property, [spread_property]);
    g.production(nonshorthand_property, [computed_property, colon, expr]);
    g.production(computed_property, [ls, expr, rs]);
    g.production(nonshorthand_property, [object_method]);
    g.production(nonshorthand_property, [get_accessor]);
    g.production(nonshorthand_property, [set_accessor]);
    g.production(
        object_method,
        [property_name, lp, runtime_params, rp, optreturn, block],
    );
    g.production(
        object_method,
        [computed_property, lp, runtime_params, rp, optreturn, block],
    );
    g.production(
        object_method,
        [string, lp, runtime_params, rp, optreturn, block],
    );
    for prefix in [vec![star], vec![kasync], vec![kasync, star]] {
        for name in [property_name, string, computed_property] {
            let mut rhs = prefix.clone();
            rhs.extend_from_slice(&[name, lp, runtime_params, rp, optreturn, block]);
            g.production(object_method, rhs);
        }
    }
    g.production(spread_property, [dot, dot, dot, expr]);
    g.production(primary, [knew, qualified_name, args]);
    g.production(primary, [knew, qualified_name, type_arguments, args]);
    g.production(primary, [knew, indexed_constructor_target, args]);
    g.production(primary, [knew, lp, nonbare_assignment, rp, args]);
    // Identifier-only arrays stay candidates until ')' selects a grouped value or an arrow.
    g.production(candidate_array, [ls, candidate_array_elements, rs]);
    g.production(noncandidate_array, [ls, noncandidate_array_elements, rs]);
    g.production(candidate_array_elements, []);
    g.production(candidate_array_elements, [comma, candidate_array_elements]);
    g.production(
        candidate_array_elements,
        [array_identifier_expr, candidate_array_tail],
    );
    g.production(candidate_array_tail, []);
    g.production(candidate_array_tail, [comma, candidate_array_elements]);
    g.production(
        noncandidate_array_elements,
        [array_value_expr, array_element_tail],
    );
    g.production(
        noncandidate_array_elements,
        [spread_element, array_element_tail],
    );
    g.production(
        noncandidate_array_elements,
        [comma, noncandidate_array_elements],
    );
    g.production(
        noncandidate_array_elements,
        [array_identifier_expr, comma, noncandidate_array_elements],
    );
    g.production(array_element_tail, []);
    g.production(array_element_tail, [comma, elements]);
    g.production(elements, []);
    g.production(elements, [comma, elements]);
    g.production(elements, [array_identifier_expr, array_element_tail]);
    g.production(elements, [array_value_expr, array_element_tail]);
    g.production(elements, [spread_element, array_element_tail]);
    // Keep every expression level on both sides of the identifier/value partition.
    for (lhs, child) in [
        (array_identifier_expr, array_identifier_assignment),
        (array_identifier_assignment, array_identifier_or),
        (array_identifier_or, array_identifier_and),
        (array_identifier_and, array_identifier_equality),
        (array_identifier_equality, array_identifier_compare),
        (array_identifier_compare, array_identifier_relational),
        (array_identifier_relational, array_identifier_additive),
        (array_identifier_additive, array_identifier_multiply),
        (array_identifier_multiply, array_identifier_unary),
        (array_identifier_unary, array_identifier_postfix),
        (array_identifier_postfix, array_identifier_primary),
        (array_identifier_primary, identifier_name),
    ] {
        g.production(lhs, [child]);
    }
    g.production(array_value_expr, [array_value_assignment]);
    g.production(array_value_assignment, [array_value_or]);
    g.production(array_value_assignment, [nullish]);
    g.production(array_value_assignment, [array_value_conditional]);
    g.production(array_value_assignment, [postfix, assign, assignment_expr]);
    g.production(
        array_value_assignment,
        [postfix, compound_assignment, assignment_expr],
    );
    g.production(array_value_assignment, [arrow_function]);
    for head in [logical_or, nullish] {
        g.production(
            array_value_conditional,
            [head, question, expr, colon, assignment_expr],
        );
    }
    for (lhs, child, full, rhs, operators) in [
        (
            array_value_or,
            array_value_and,
            logical_or,
            logical_and,
            &[or][..],
        ),
        (
            array_value_and,
            array_value_equality,
            logical_and,
            equality,
            &[and][..],
        ),
        (
            array_value_equality,
            array_value_compare,
            equality,
            compare,
            &[eq, neq, strict_eq, strict_neq][..],
        ),
        (
            array_value_additive,
            array_value_multiply,
            additive,
            multiply,
            &[plus, minus][..],
        ),
        (
            array_value_multiply,
            array_value_unary,
            multiply,
            unary,
            &[star, slash, percent][..],
        ),
    ] {
        g.production(lhs, [child]);
        for &operator in operators {
            g.production(lhs, [full, operator, rhs]);
        }
    }
    g.production(array_value_compare, [array_value_relational]);
    g.production(array_value_and, [bitwise_or]);
    g.production(array_value_and, [logical_and, and, bitwise_or]);
    g.production(array_value_compare, [asserted_compare]);
    g.production(array_value_relational, [array_value_additive]);
    for operator in [lt, lte, gt, gte, kin, kinstanceof] {
        g.production(array_value_relational, [relational, operator, additive]);
    }
    g.production(array_value_unary, [array_value_postfix]);
    for token in [not, plus, minus, inc, dec, kawait, ktypeof, kvoid, kdelete] {
        g.production(array_value_unary, [token, unary]);
    }
    g.production(array_value_postfix, [array_value_primary]);
    g.production(array_value_postfix, [postfix, dot, property_name]);
    g.production(array_value_postfix, [postfix, qdot, property_name]);
    g.production(array_value_postfix, [postfix, qdot, args]);
    g.production(array_value_postfix, [postfix, qdot, ls, expr, rs]);
    g.production(array_value_postfix, [postfix, ls, expr, rs]);
    g.production(array_value_postfix, [call]);
    g.production(array_value_postfix, [postfix, inc]);
    g.production(array_value_postfix, [postfix, dec]);
    g.production(array_value_postfix, [non_null]);
    g.production(array_value_postfix, [tagged_template]);
    for node in [
        number,
        string,
        template_string,
        regular_expression,
        import_meta,
        dynamic_import,
        function_expression,
        class_expression,
        ktrue,
        kfalse,
        knull,
        parenthesized_name,
        parenthesized_default,
        parenthesized_object_candidate,
        candidate_array,
        noncandidate_array,
        object_literal,
    ] {
        g.production(array_value_primary, [node]);
    }
    g.production(array_value_primary, [lp, nonbare_assignment, rp]);
    g.production(array_value_primary, [knew, qualified_name, args]);
    g.production(
        array_value_primary,
        [knew, qualified_name, type_arguments, args],
    );
    g.production(
        array_value_primary,
        [knew, indexed_constructor_target, args],
    );
    g.production(
        array_value_primary,
        [knew, lp, nonbare_assignment, rp, args],
    );
    // Keep a bare name shared until ')' or '?:' selects its parenthesized form.
    g.production(bare_name, [identifier_name]);
    g.production(parenthesized_name, [lp, bare_name, rp]);
    g.production(bare_assignment, [bare_name, assign, assignment_expr]);
    g.production(parenthesized_default, [lp, bare_assignment, rp]);
    g.production(
        sequence_expression,
        [nonbare_assignment, comma, assignment_expr],
    );
    g.production(
        sequence_expression,
        [sequence_expression, comma, assignment_expr],
    );
    g.production(parenthesized_sequence, [lp, sequence_expression, rp]);
    // Keep shorthand objects and identifier/holes arrays on the same closed candidate chain.
    g.production(candidate_expr, [candidate_assignment]);
    g.production(candidate_assignment, [candidate_or]);
    g.production(candidate_or, [candidate_and]);
    g.production(candidate_and, [candidate_equality]);
    g.production(candidate_equality, [candidate_compare]);
    g.production(candidate_compare, [candidate_relational]);
    g.production(candidate_relational, [candidate_additive]);
    g.production(candidate_additive, [candidate_multiply]);
    g.production(candidate_multiply, [candidate_unary]);
    g.production(candidate_unary, [candidate_postfix]);
    g.production(candidate_postfix, [candidate_primary]);
    g.production(candidate_primary, [candidate_object]);
    g.production(candidate_primary, [candidate_array]);
    g.production(candidate_expr_list, [candidate_expr]);
    g.production(
        candidate_expr_list,
        [candidate_expr_list, comma, candidate_expr],
    );
    g.production(parenthesized_object_candidate, [lp, candidate_expr, rp]);
    g.production(nonbare_assignment, [nonbare_or]);
    g.production(nonbare_assignment, [nullish]);
    g.production(nonbare_assignment, [nonbare_conditional]);
    g.production(
        nonbare_assignment,
        [nonbare_postfix, assign, assignment_expr],
    );
    g.production(
        nonbare_assignment,
        [candidate_postfix, assign, assignment_expr],
    );
    g.production(
        nonbare_assignment,
        [postfix, compound_assignment, assignment_expr],
    );
    g.production(nonbare_assignment, [arrow_function]);
    for head in [bare_name, nonbare_or, nullish, candidate_or] {
        g.production(
            nonbare_conditional,
            [head, question, expr, colon, assignment_expr],
        );
    }
    for (lhs, child, full, rhs, operators) in [
        (nonbare_or, nonbare_and, logical_or, logical_and, &[or][..]),
        (
            nonbare_and,
            nonbare_equality,
            logical_and,
            equality,
            &[and][..],
        ),
        (
            nonbare_equality,
            nonbare_compare,
            equality,
            compare,
            &[eq, neq, strict_eq, strict_neq][..],
        ),
        (
            nonbare_additive,
            nonbare_multiply,
            additive,
            multiply,
            &[plus, minus][..],
        ),
        (
            nonbare_multiply,
            nonbare_unary,
            multiply,
            unary,
            &[star, slash, percent][..],
        ),
    ] {
        g.production(lhs, [child]);
        for &operator in operators {
            g.production(lhs, [full, operator, rhs]);
        }
    }
    g.production(nonbare_relational, [nonbare_additive]);
    for operator in [lt, lte, gt, gte, kin, kinstanceof] {
        g.production(nonbare_relational, [relational, operator, additive]);
    }
    g.production(nonbare_compare, [nonbare_relational]);
    g.production(nonbare_and, [bitwise_or]);
    g.production(nonbare_and, [logical_and, and, bitwise_or]);
    g.production(nonbare_compare, [asserted_compare]);
    g.production(nonbare_unary, [nonbare_postfix]);
    for token in [not, plus, minus, inc, dec, kawait, ktypeof, kvoid, kdelete] {
        g.production(nonbare_unary, [token, unary]);
    }
    g.production(nonbare_postfix, [nonbare_primary]);
    g.production(nonbare_postfix, [postfix, dot, property_name]);
    g.production(nonbare_postfix, [postfix, qdot, property_name]);
    g.production(nonbare_postfix, [postfix, qdot, args]);
    g.production(nonbare_postfix, [postfix, qdot, ls, expr, rs]);
    g.production(nonbare_postfix, [postfix, ls, expr, rs]);
    g.production(nonbare_postfix, [call]);
    g.production(nonbare_postfix, [postfix, inc]);
    g.production(nonbare_postfix, [postfix, dec]);
    g.production(nonbare_postfix, [non_null]);
    g.production(nonbare_postfix, [tagged_template]);
    for token in [
        number,
        string,
        template_string,
        regular_expression,
        ktrue,
        kfalse,
        knull,
    ] {
        g.production(nonbare_primary, [token]);
    }
    for node in [
        import_meta,
        dynamic_import,
        function_expression,
        noncandidate_object,
        parenthesized_name,
        parenthesized_default,
        parenthesized_object_candidate,
    ] {
        g.production(nonbare_primary, [node]);
    }
    g.production(nonbare_primary, [lp, nonbare_assignment, rp]);
    g.production(nonbare_primary, [noncandidate_array]);
    g.production(nonbare_primary, [knew, qualified_name, args]);
    g.production(nonbare_primary, [class_expression]);
    g.production(
        nonbare_primary,
        [knew, qualified_name, type_arguments, args],
    );
    g.production(nonbare_primary, [knew, indexed_constructor_target, args]);
    g.production(nonbare_primary, [knew, lp, nonbare_assignment, rp, args]);
    for token in [
        plus_assign,
        minus_assign,
        multiply_assign,
        divide_assign,
        remainder_assign,
        nullish_assign,
        or_assign,
        and_assign,
    ] {
        g.production(compound_assignment, [token]);
    }
    g.start(doc);
    g.compile().expect("valid TypeScript subset grammar")
}

fn identifier() -> Regex {
    let a = Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::byte(b'_'),
        Regex::byte(b'$'),
    ]);
    Regex::sequence([
        a.clone(),
        Regex::choice([a, Regex::range(b'0', b'9')]).zero_or_more(),
    ])
}
fn quoted(q: u8) -> Regex {
    Regex::sequence([
        Regex::byte(q),
        Regex::choice([
            Regex::sequence([
                Regex::byte(b'\\'),
                Regex::choice([
                    Regex::range(1, 9),
                    Regex::range(11, 12),
                    Regex::range(14, 255),
                ]),
            ]),
            not_bytes(&[0, b'\\', b'\r', b'\n', q]),
        ])
        .zero_or_more(),
        Regex::byte(q),
    ])
}
fn not_bytes(bytes: &[u8]) -> Regex {
    let mut ranges = Vec::new();
    let mut start = 0u16;
    for n in 0..=256u16 {
        if n == 256 || bytes.contains(&(n as u8)) {
            if start < n {
                ranges.push((start as u8, (n - 1) as u8));
            }
            start = n + 1;
        }
    }
    Regex::Bytes(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grammar_is_stable() {
        let a = grammar() as *const _;
        assert_eq!(a, grammar() as *const _);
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
            "program",
            "variable_declaration",
            "function_declaration",
            "function_expression",
            "function_type",
            "constructor_type",
            "tuple_type",
            "tuple_elements",
            "trailing_tuple_elements",
            "tuple_element",
            "named_tuple_element",
            "optional_tuple_type",
            "rest_tuple_type",
            "generic_parameters",
            "generic_parameter",
            "trailing_generic_parameter_list",
            "trailing_parameter_list",
            "trailing_runtime_parameter_list",
            "trailing_argument_list",
            "arrow_function",
            "conditional_expression",
            "parenthesized_identifier",
            "parenthesized_conditional_expression",
            "parenthesized_object_candidate",
            "object_candidate_expression",
            "object_candidate_postfix_expression",
            "candidate_object",
            "noncandidate_object",
            "candidate_array",
            "noncandidate_array",
            "candidate_array_elements",
            "noncandidate_array_elements",
            "array_identifier_expression",
            "array_identifier_postfix_expression",
            "array_value_expression",
            "array_value_conditional_expression",
            "array_value_postfix_expression",
            "shorthand_property",
            "nonshorthand_property",
            "object_literal",
            "type_assertion",
            "satisfies_expression",
            "statement_satisfies_expression",
            "satisfies_token",
            "keyof_type_assertion",
            "void_type_qualified_name",
            "void_type_identifier_name",
            "void_type_identifier",
            "type_qualified_name",
            "type_identifier_name",
            "type_identifier",
            "parenthesized_nontrivial_intersection",
            "keyof_type",
            "infer_type",
            "infer_token",
            "mapped_type",
            "mapped_type_member",
            "mapped_type_optional",
            "mapped_type_terminator",
            "conditional_type",
            "assertion_intersection",
            "assertion_union",
            "function_type_assertion",
            "function_assertion_intersection",
            "assertion_target",
            "enum_declaration",
            "enum_member",
            "template_string",
            "tagged_template_expression",
            "taggable_postfix_expression",
            "statement_tagged_template_expression",
            "statement_taggable_postfix_expression",
            "property_keyword_identifier_name",
            "property_keyword_identifier",
            "template_substitution",
            "template_text",
            "template_escape",
            "regular_expression",
            "regular_expression_body",
            "regular_expression_item",
            "regular_expression_character",
            "regular_expression_escape",
            "regular_expression_class",
            "regular_expression_class_body",
            "regular_expression_class_item",
            "regular_expression_class_character",
            "regular_expression_class_escape",
            "regular_expression_start",
            "general_regular_expression_start",
            "regular_expression_text",
            "regular_expression_initial_text",
            "regular_expression_escape_token",
            "regular_expression_class_start",
            "regular_expression_class_end",
            "regular_expression_class_text",
            "regular_expression_class_escape_token",
            "regular_expression_end",
            "compound_assignment_operator",
            "??=",
            "||=",
            "&&=",
            "binding_pattern",
            "object_binding_pattern",
            "binding_property",
            "rest_binding",
            "array_binding_pattern",
            "array_rest_binding",
            "binding_element",
            "leading_union_type",
            "leading_intersection_type",
            "type_predicate",
            "assertion_predicate",
            "assertion_type_predicate",
            "assertion_parameter_name",
            "assertion_parameter_identifier",
            "assertion_parameter_token",
            "asserts_token",
            "parenthesized_type",
            "parenthesized_type_query",
            "typeof_type_query",
            "parameter",
            "runtime_parameter",
            "runtime_parameters",
            "typed_arrow_parameter",
            "untyped_rest_arrow_parameter",
            "statement_block",
            "switch_statement",
            "switch_clauses",
            "switch_clause",
            "break_statement",
            "if_statement",
            "while_statement",
            "for_statement",
            "unmatched_for_statement",
            "return_statement",
            "interface_declaration",
            "property_signature",
            "final_property_signature",
            "method_signature",
            "final_method_signature",
            "async_field_identifier",
            "contextual_field_identifier",
            "import_declaration",
            "import_name",
            "export_declaration",
            "export_names",
            "trailing_export_names",
            "export_name",
            "exported_type_name",
            "type_keyword",
            "type_alias_declaration",
            "class_declaration",
            "class_expression",
            "class_expression_extends",
            "get_accessor",
            "set_accessor",
            "setter_parameter",
            "spread_element",
            "non_null_expression",
            "statement_non_null_expression",
            "computed_property",
            "computed_type_property",
            "computed_type_expression",
            "computed_type_assignment_expression",
            "computed_type_logical_or_expression",
            "computed_type_logical_and_expression",
            "computed_type_equality_expression",
            "computed_type_comparison_expression",
            "computed_type_relational_expression",
            "computed_type_additive_expression",
            "computed_type_multiplicative_expression",
            "computed_type_unary_expression",
            "computed_type_postfix_expression",
            "computed_type_base_postfix_expression",
            "computed_type_primary_expression",
            "index_signature",
            "final_index_signature",
            "invalid_hex_number",
            "invalid_binary_or_octal_number",
            "invalid_decimal_exponent",
            "dynamic_import_expression",
            "object_method",
            "expression",
            "postfix_expression",
        ] {
            assert!(names.contains(&name), "missing {name}");
        }
        for name in [
            "async_field_identifier",
            "constructor_type",
            "type_assertion",
            "satisfies_expression",
            "statement_satisfies_expression",
            "satisfies_token",
            "keyof_type_assertion",
            "keyof_type",
            "parenthesized_type_query",
            "typeof_type_query",
            "infer_type",
            "infer_token",
            "assertion_intersection",
            "assertion_union",
            "assertion_target",
            "class_member",
            "class_expression",
            "object_method",
            "computed_property",
            "final_method_signature",
            "identifier_token",
            "asserts_token",
            "assertion_parameter_token",
            "type_predicate",
            "assertion_predicate",
            "assertion_type_predicate",
            "number",
            "expression",
            "postfix_expression",
            "statement_postfix_expression",
            "parenthesized_postfix_expression",
            "array_value_expression",
            "array_value_postfix_expression",
            "call_expression",
            "statement_call_expression",
            "for_statement",
            "unmatched_for_statement",
            "computed_type_property",
            "computed_type_expression",
            "computed_type_postfix_expression",
            "computed_type_base_postfix_expression",
            "export_declaration",
            "export_name",
            "exported_type_name",
        ] {
            let index = names.iter().position(|value| *value == name).unwrap();
            assert_ne!(
                unsafe { *g.symbol_flags.add(index) } & asast_abi::SYMBOL_NAMED,
                0,
                "unnamed {name}",
            );
        }
        for name in [
            "identifier",
            "identifier_name",
            "export_names",
            "trailing_export_names",
            "type_keyword",
            "export",
            "from",
            "as",
            "assertion_parameter_name",
            "assertion_parameter_identifier",
            "qualified_name",
            "type_qualified_name",
            "type_identifier_name",
            "type_identifier",
            "optional_return_type",
            "indexed_constructor_target",
            "arguments",
            "argument_list",
            "trailing_argument_list",
            "assignment_expression",
            "logical_or_expression",
            "logical_and_expression",
            "equality_expression",
            "comparison_expression",
            "relational_expression",
            "additive_expression",
            "multiplicative_expression",
            "unary_expression",
            "primary_expression",
            "statement_expression",
            "statement_assignment",
            "statement_logical_or",
            "statement_logical_and",
            "statement_equality",
            "statement_compare",
            "statement_relational",
            "statement_additive",
            "statement_multiply",
            "statement_unary",
            "statement_primary",
            "parenthesized_assignment_expression",
            "parenthesized_logical_or_expression",
            "parenthesized_logical_and_expression",
            "parenthesized_equality_expression",
            "parenthesized_comparison_expression",
            "parenthesized_relational_expression",
            "parenthesized_additive_expression",
            "parenthesized_multiplicative_expression",
            "parenthesized_unary_expression",
            "parenthesized_primary_expression",
            "array_value_assignment_expression",
            "array_value_logical_or_expression",
            "array_value_logical_and_expression",
            "array_value_equality_expression",
            "array_value_comparison_expression",
            "array_value_relational_expression",
            "array_value_additive_expression",
            "array_value_multiplicative_expression",
            "array_value_unary_expression",
            "array_value_primary_expression",
            "type_postfix",
            "type_atom",
            "class_extends",
            "class_expression_extends",
            "contextual_field_identifier",
            "invalid_hex_number",
            "invalid_binary_or_octal_number",
            "invalid_decimal_exponent",
            "for",
            "await",
            "of",
            "computed_type_assignment_expression",
            "computed_type_logical_or_expression",
            "computed_type_logical_and_expression",
            "computed_type_equality_expression",
            "computed_type_comparison_expression",
            "computed_type_relational_expression",
            "computed_type_additive_expression",
            "computed_type_multiplicative_expression",
            "computed_type_unary_expression",
            "computed_type_primary_expression",
        ] {
            let index = names.iter().position(|value| *value == name).unwrap();
            assert_eq!(
                unsafe { *g.symbol_flags.add(index) } & asast_abi::SYMBOL_NAMED,
                0,
                "named {name}",
            );
        }
    }
}
