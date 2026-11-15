//! A bounded PHP syntax subset for the shared table-driven parser.
//!
//! Supports inline text and PHP tags, including tags inside control blocks.
//! Supports namespaces,
//! qualified imports, interfaces, functions, classes, properties, methods, blocks,
//! common control flow, arrays, calls, and precedence-ordered expressions.
//! It includes traits, typed properties, nullable types, array pairs,
//! static members, common null-coalescing expressions, closures, and arrow functions.
//! It keeps HTML bodies as inline text and omits generics and other PHP syntax.
//! Identifiers are ASCII.

use std::sync::OnceLock;

use asast_abi::{Grammar, ModeAction, ModeGrammar};
use asast_grammar::{GrammarBuilder, LexerMode, Limits, OwnedGrammar, Regex};

/// Return immutable parser tables that remain valid for the process lifetime.
pub fn grammar() -> &'static Grammar {
    tables(false).as_abi()
}

/// Return mode tables for mixed source, comments, nowdocs, and heredocs.
pub fn mode_grammar() -> &'static ModeGrammar {
    tables(false).as_mode_abi().expect("PHP lexer modes")
}

/// Return mode tables for PHP source without mixed HTML content or PHP tags.
pub fn php_only_mode_grammar() -> &'static ModeGrammar {
    tables(true).as_mode_abi().expect("PHP lexer modes")
}

fn tables(php_only: bool) -> &'static OwnedGrammar {
    static MIXED_TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    static PHP_ONLY_TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    let tables = if php_only {
        &PHP_ONLY_TABLES
    } else {
        &MIXED_TABLES
    };
    tables.get_or_init(|| build(php_only).expect("valid built-in PHP grammar"))
}

fn build(php_only: bool) -> Result<OwnedGrammar, asast_grammar::CompileError> {
    let mut g = GrammarBuilder::new();
    g.limits(Limits {
        max_lr_states: 40_960,
        max_lr_items: 16_000_000,
        ..Limits::default()
    });
    let mut tokens = Vec::new();
    let words = [
        "php",
        "namespace",
        "use",
        "interface",
        "trait",
        "abstract",
        "final",
        "extends",
        "implements",
        "function",
        "fn",
        "class",
        "public",
        "protected",
        "private",
        "static",
        "if",
        "else",
        "while",
        "for",
        "foreach",
        "as",
        "return",
        "echo",
        "new",
        "true",
        "false",
        "null",
        "int",
        "float",
        "string",
        "bool",
        "void",
        "array",
        "const",
        "instanceof",
        "throw",
        "elseif",
        "try",
        "catch",
        "finally",
        "match",
        "readonly",
        "default",
    ];
    let mut kw = Vec::new();
    for word in words {
        kw.push(g.terminal(format!("keyword_{word}"), Regex::literal(word), false));
    }
    let (
        namespace_kw,
        use_kw,
        interface_kw,
        trait_kw,
        abstract_kw,
        final_kw,
        extends_kw,
        implements_kw,
        function_kw,
        fn_kw,
        class_kw,
        public_kw,
        protected_kw,
        private_kw,
        static_kw,
        if_kw,
        else_kw,
        while_kw,
        for_kw,
        foreach_kw,
        as_kw,
        return_kw,
        echo_kw,
        new_kw,
        true_kw,
        false_kw,
        null_kw,
        int_kw,
        float_kw,
        string_kw,
        bool_kw,
        void_kw,
        array_kw,
        const_kw,
        instanceof_kw,
        throw_kw,
        elseif_kw,
        try_kw,
        catch_kw,
        finally_kw,
        match_kw,
        readonly_kw,
        default_kw,
    ) = (
        kw[1], kw[2], kw[3], kw[4], kw[5], kw[6], kw[7], kw[8], kw[9], kw[10], kw[11], kw[12],
        kw[13], kw[14], kw[15], kw[16], kw[17], kw[18], kw[19], kw[20], kw[21], kw[22], kw[23],
        kw[24], kw[25], kw[26], kw[27], kw[28], kw[29], kw[30], kw[31], kw[32], kw[33], kw[34],
        kw[35], kw[36], kw[37], kw[38], kw[39], kw[40], kw[41], kw[42], kw[43],
    );
    let open = g.terminal(
        "open_tag",
        Regex::sequence([
            Regex::literal("<?"),
            Regex::bytes(b"pP"),
            Regex::bytes(b"hH"),
            Regex::bytes(b"pP"),
        ]),
        false,
    );
    tokens.push(open);
    let clone_kw = g.terminal("keyword_clone", Regex::literal("clone"), false);
    tokens.push(clone_kw);
    let do_kw = g.terminal("keyword_do", Regex::literal("do"), false);
    tokens.push(do_kw);
    let object_kw = g.terminal("keyword_object", Regex::literal("object"), false);
    tokens.push(object_kw);
    let include_keywords: Vec<_> = ["include", "include_once", "require", "require_once"]
        .into_iter()
        .map(|word| g.terminal(format!("keyword_{word}"), Regex::literal(word), false))
        .collect();
    let yield_kw = g.terminal("keyword_yield", Regex::literal("yield"), false);
    let from_kw = g.terminal("keyword_from", Regex::literal("from"), false);
    let spaceship = g.terminal("spaceship", Regex::literal("<=>"), false);
    let enum_kw = g.terminal("keyword_enum", Regex::literal("enum"), false);
    let case_kw = g.terminal("keyword_case", Regex::literal("case"), false);
    let switch_kw = g.terminal("keyword_switch", Regex::literal("switch"), false);
    let break_kw = g.terminal("keyword_break", Regex::literal("break"), false);
    let continue_kw = g.terminal("keyword_continue", Regex::literal("continue"), false);
    let goto_kw = g.terminal("keyword_goto", Regex::literal("goto"), false);
    let attribute_start = g.terminal("attribute_start", Regex::literal("#["), false);
    tokens.push(attribute_start);
    let punct = [
        "?>", "{", "}", "(", ")", "[", "]", ";", ",", ":", "->", "::", "=", "+=", "-=", ".", "?",
        "||", "&&", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "=>", "??",
        "===", "!==", "|", "&", "@", "...", "??=", "++", "--", ".=", "*=", "/=", "%=", "?->",
    ];
    let mut p = Vec::new();
    for s in punct {
        let pattern = if s == "?>" {
            Regex::sequence([
                Regex::literal(s),
                Regex::choice([Regex::literal("\r\n"), Regex::bytes(b"\r\n")]).optional(),
            ])
        } else {
            Regex::literal(s)
        };
        let t = g.terminal(format!("punct_{s}"), pattern, false);
        tokens.push(t);
        p.push(t);
    }
    let insteadof_kw = g.terminal("keyword_insteadof", Regex::literal("insteadof"), false);
    tokens.push(insteadof_kw);
    let namespace_separator = g.terminal("namespace_separator", Regex::literal("\\"), false);
    tokens.push(namespace_separator);
    let (
        close,
        lb,
        rb,
        lp,
        rp,
        ls,
        rs,
        semi,
        comma,
        colon,
        arrow,
        scope,
        eq,
        add_eq,
        sub_eq,
        dot,
        question,
        oror,
        andand,
        eqeq,
        ne,
        le,
        ge,
        lt,
        gt,
        plus,
        minus,
        star,
        slash,
        percent,
        bang,
        fat_arrow,
        coalesce,
        strict_eq,
        strict_ne,
        pipe,
        amp,
        at,
    ) = (
        p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7], p[8], p[9], p[10], p[11], p[12], p[13],
        p[14], p[15], p[16], p[17], p[18], p[19], p[20], p[21], p[22], p[23], p[24], p[25], p[26],
        p[27], p[28], p[29], p[30], p[31], p[32], p[33], p[34], p[35], p[36], p[37],
    );
    let ellipsis = p[38];
    let coalesce_eq = p[39];
    let increment = p[40];
    let decrement = p[41];
    let concat_eq = p[42];
    let mul_eq = p[43];
    let div_eq = p[44];
    let rem_eq = p[45];
    let nullsafe_arrow = p[46];
    let caret = g.terminal("punct_^", Regex::literal("^"), false);
    let and_eq = g.terminal("punct_&=", Regex::literal("&="), false);
    let or_eq = g.terminal("punct_|=", Regex::literal("|="), false);
    let xor_eq = g.terminal("punct_^=", Regex::literal("^="), false);
    let power = g.terminal("punct_**", Regex::literal("**"), false);
    let power_eq = g.terminal("punct_**=", Regex::literal("**="), false);
    let dollar = g.terminal("dollar", Regex::literal("$"), false);
    tokens.push(dollar);
    let identifier = g.terminal("identifier", ident(), true);
    let variable = identifier;
    let separated_digits = |digit: Regex| {
        Regex::sequence([
            digit.clone(),
            Regex::sequence([Regex::byte(b'_').optional(), digit]).zero_or_more(),
        ])
    };
    let digits = separated_digits(Regex::range(b'0', b'9'));
    let integer = g.terminal(
        "integer",
        Regex::choice([
            digits.clone(),
            Regex::sequence([
                Regex::byte(b'0'),
                Regex::bytes(b"xX"),
                separated_digits(Regex::choice([
                    Regex::range(b'0', b'9'),
                    Regex::range(b'a', b'f'),
                    Regex::range(b'A', b'F'),
                ])),
            ]),
            Regex::sequence([
                Regex::byte(b'0'),
                Regex::bytes(b"bB"),
                separated_digits(Regex::bytes(b"01")),
            ]),
            Regex::sequence([
                Regex::byte(b'0'),
                Regex::bytes(b"oO"),
                separated_digits(Regex::range(b'0', b'7')),
            ]),
        ]),
        true,
    );
    let exponent = Regex::sequence([
        Regex::bytes(b"eE"),
        Regex::bytes(b"+-").optional(),
        digits.clone(),
    ]);
    let float = g.terminal(
        "float",
        Regex::choice([
            Regex::sequence([
                Regex::choice([
                    Regex::sequence([digits.clone(), Regex::byte(b'.'), digits.clone().optional()]),
                    Regex::sequence([Regex::byte(b'.'), digits.clone()]),
                ]),
                exponent.clone().optional(),
            ]),
            Regex::sequence([digits, exponent]),
        ]),
        true,
    );
    let single = g.terminal("single_quoted_string", quoted(b'\''), true);
    let double = g.terminal("double_quoted_string", quoted(b'"'), true);
    for t in [variable, identifier, integer, float, single, double] {
        tokens.push(t);
    }
    g.skip("whitespace", Regex::bytes(b" \t\r").one_or_more());
    g.skip("newline", Regex::byte(b'\n'));
    let line_comment = g.skip(
        "line_comment",
        Regex::choice([
            Regex::sequence([
                Regex::literal("//"),
                Regex::Bytes(vec![(0, 9), (11, 12), (14, 255)]).zero_or_more(),
            ]),
            Regex::sequence([
                Regex::byte(b'#'),
                Regex::sequence([
                    Regex::Bytes(vec![(0, 9), (11, 12), (14, b'[' - 1), (b'[' + 1, 255)]),
                    Regex::Bytes(vec![(0, 9), (11, 12), (14, 255)]).zero_or_more(),
                ])
                .optional(),
            ]),
        ]),
    );
    let not_star = Regex::Bytes(vec![(0, b'*' - 1), (b'*' + 1, 255)]);
    let not_slash = Regex::Bytes(vec![(0, b'/' - 1), (b'/' + 1, 255)]);
    let stars = Regex::byte(b'*').one_or_more();
    g.skip(
        "block_comment",
        Regex::sequence([
            Regex::literal("/*"),
            Regex::choice([not_star, Regex::sequence([stars.clone(), not_slash])]).zero_or_more(),
            stars,
            Regex::byte(b'/'),
        ]),
    );

    let nowdoc_open = g.terminal("nowdoc_open", Regex::literal("<<<"), false);
    let nowdoc_delimiter = g.terminal(
        "nowdoc_delimiter",
        Regex::sequence([Regex::byte(b'\''), ident(), Regex::byte(b'\'')]),
        true,
    );
    let nowdoc_text = g.terminal(
        "nowdoc_text",
        Regex::Bytes(vec![(0, 9), (11, 255)]).one_or_more(),
        true,
    );
    let nowdoc_newline = g.terminal("nowdoc_newline", Regex::byte(b'\n'), false);
    let nowdoc_close = g.terminal("nowdoc_close", Regex::choice([]), true);
    let php_mode = if php_only {
        LexerMode::DEFAULT
    } else {
        g.lexer_mode("php")
    };
    let capture_mode = g.lexer_mode("nowdoc_delimiter");
    let header_mode = g.lexer_mode("nowdoc_header_end");
    let body_mode = g.lexer_mode("nowdoc_body");
    let header_newline = g.skip(
        "nowdoc_header_newline",
        Regex::sequence([Regex::byte(b'\r').optional(), Regex::byte(b'\n')]),
    );
    g.set_token_modes(header_newline, &[header_mode]);
    g.set_token_modes(nowdoc_delimiter, &[capture_mode]);
    g.set_token_modes(nowdoc_text, &[body_mode]);
    g.set_token_modes(nowdoc_newline, &[body_mode]);
    g.set_token_modes(nowdoc_close, &[]);
    let header_space = g.skip("nowdoc_header_space", Regex::bytes(b" \t").one_or_more());
    g.set_token_modes(header_space, &[capture_mode]);
    g.mode_action(
        php_mode,
        nowdoc_open,
        ModeAction {
            operation: asast_abi::MODE_ENTER,
            target: header_mode.id() << 16 | capture_mode.id(),
        },
    );
    g.capture_delimiter(
        capture_mode,
        nowdoc_delimiter,
        body_mode,
        nowdoc_close,
        asast_abi::CAPTURE_TRIM_PAIR
            | asast_abi::CAPTURE_IDENTIFIER_BOUNDARY
            | asast_abi::CAPTURE_VALIDATE_INDENT,
    );
    g.mode_action(
        header_mode,
        header_newline,
        ModeAction {
            operation: asast_abi::MODE_BEGIN,
            target: php_mode.id() + 1,
        },
    );
    g.mode_action(
        body_mode,
        nowdoc_close,
        ModeAction {
            operation: asast_abi::MODE_POP,
            target: 0,
        },
    );
    let nowdoc = g.nonterminal("nowdoc", true);
    let nowdoc_body = g.nonterminal("nowdoc_body", true);
    g.production(
        nowdoc,
        [nowdoc_open, nowdoc_delimiter, nowdoc_body, nowdoc_close],
    );
    g.production(nowdoc_body, []);
    g.production(nowdoc_body, [nowdoc_body, nowdoc_text, nowdoc_newline]);
    g.production(nowdoc_body, [nowdoc_body, nowdoc_newline]);

    let heredoc_mode = g.lexer_mode("heredoc_body");
    let interpolation_mode = g.lexer_mode("heredoc_interpolation");
    let heredoc_delimiter = g.terminal("heredoc_delimiter", ident(), true);
    let quoted_heredoc_delimiter = g.terminal(
        "quoted_heredoc_delimiter",
        Regex::sequence([Regex::byte(b'"'), ident(), Regex::byte(b'"')]),
        true,
    );
    let heredoc_close = g.terminal("heredoc_close", Regex::choice([]), true);
    let heredoc_text = g.terminal(
        "heredoc_text",
        Regex::Bytes(vec![(0, 9), (11, 35), (37, 91), (93, 122), (124, 255)]).one_or_more(),
        true,
    );
    let heredoc_escape = g.terminal(
        "heredoc_escape",
        Regex::sequence([
            Regex::byte(b'\\'),
            Regex::choice([
                Regex::bytes(b"nrtvef\\$\""),
                Regex::sequence([
                    Regex::range(b'0', b'7'),
                    Regex::range(b'0', b'7').optional(),
                    Regex::range(b'0', b'7').optional(),
                ]),
                Regex::sequence([
                    Regex::byte(b'x'),
                    Regex::bytes(b"0123456789abcdefABCDEF"),
                    Regex::bytes(b"0123456789abcdefABCDEF").optional(),
                ]),
                Regex::sequence([
                    Regex::literal("u{"),
                    Regex::bytes(b"0123456789abcdefABCDEF").one_or_more(),
                    Regex::byte(b'}'),
                ]),
            ]),
        ]),
        true,
    );
    let heredoc_variable = g.terminal(
        "heredoc_simple_variable",
        Regex::sequence([Regex::byte(b'$'), ident()]),
        true,
    );
    let unsupported_interpolation = g.terminal(
        "unsupported_heredoc_interpolation",
        Regex::choice([
            Regex::literal("${"),
            Regex::sequence([
                Regex::byte(b'$'),
                ident(),
                Regex::choice([Regex::literal("->"), Regex::literal("[")]),
            ]),
        ]),
        false,
    );
    let heredoc_brace = g.terminal("heredoc_literal_brace", Regex::byte(b'{'), true);
    let heredoc_dollar = g.terminal("heredoc_literal_dollar", Regex::byte(b'$'), true);
    let heredoc_backslash = g.terminal("heredoc_literal_backslash", Regex::byte(b'\\'), true);
    let interpolation_start =
        g.terminal("heredoc_interpolation_start", Regex::literal("{$"), false);
    for token in [heredoc_delimiter, quoted_heredoc_delimiter] {
        g.set_token_modes(token, &[capture_mode]);
    }
    g.set_token_modes(heredoc_close, &[]);
    for token in [
        heredoc_text,
        heredoc_escape,
        heredoc_variable,
        unsupported_interpolation,
        heredoc_brace,
        heredoc_dollar,
        heredoc_backslash,
        interpolation_start,
    ] {
        g.set_token_modes(token, &[heredoc_mode]);
    }
    g.set_token_modes(nowdoc_newline, &[body_mode, heredoc_mode]);
    g.copy_lexer_mode(LexerMode::DEFAULT, interpolation_mode);
    // Nested heredocs need a separate saved return mode and remain unsupported.
    g.set_token_modes(nowdoc_open, &[LexerMode::DEFAULT]);
    for (token, trim) in [
        (heredoc_delimiter, 0),
        (quoted_heredoc_delimiter, asast_abi::CAPTURE_TRIM_PAIR),
    ] {
        g.capture_delimiter(
            capture_mode,
            token,
            heredoc_mode,
            heredoc_close,
            trim | asast_abi::CAPTURE_IDENTIFIER_BOUNDARY | asast_abi::CAPTURE_VALIDATE_INDENT,
        );
    }
    g.mode_action(
        heredoc_mode,
        heredoc_close,
        ModeAction {
            operation: asast_abi::MODE_POP,
            target: 0,
        },
    );
    g.mode_action(
        heredoc_mode,
        interpolation_start,
        ModeAction {
            operation: asast_abi::MODE_PUSH,
            target: interpolation_mode.id(),
        },
    );
    for (token, operation) in [(lb, asast_abi::MODE_OPEN), (rb, asast_abi::MODE_CLOSE)] {
        g.mode_action(
            interpolation_mode,
            token,
            ModeAction {
                operation,
                target: 0,
            },
        );
    }
    let heredoc = g.nonterminal("heredoc", true);
    let heredoc_body = g.nonterminal("heredoc_body", true);
    let heredoc_part = g.nonterminal("heredoc_part", true);
    let heredoc_interpolation = g.nonterminal("heredoc_interpolation", true);
    let interpolated_postfix = g.nonterminal("heredoc_postfix_expression", true);
    for delimiter in [heredoc_delimiter, quoted_heredoc_delimiter] {
        g.production(
            heredoc,
            [nowdoc_open, delimiter, heredoc_body, heredoc_close],
        );
    }
    g.production(heredoc_body, []);
    g.production(heredoc_body, [heredoc_body, heredoc_part]);
    for token in [
        heredoc_text,
        heredoc_escape,
        heredoc_variable,
        heredoc_brace,
        heredoc_dollar,
        heredoc_backslash,
        nowdoc_newline,
        heredoc_interpolation,
    ] {
        g.production(heredoc_part, [token]);
    }

    // Validate the byte after a PHP prefix before enabling PHP tokens.
    let prefix_mode = g.lexer_mode("php_tag_boundary");
    let comment_mode = g.lexer_mode("php_line_comment");
    if !php_only {
        g.copy_lexer_mode(LexerMode::DEFAULT, php_mode);
        g.copy_lexer_mode(prefix_mode, LexerMode::DEFAULT);
    }
    if php_only {
        g.set_token_modes(open, &[]);
    } else {
        g.set_token_modes(open, &[LexerMode::DEFAULT, prefix_mode]);
    }
    g.set_token_modes(close, &[php_mode, comment_mode]);
    g.set_token_modes(nowdoc_open, &[php_mode]);
    g.set_token_modes(line_comment, &[interpolation_mode]);
    let comment_start = g.skip(
        "php_line_comment_start",
        Regex::choice([Regex::literal("//"), Regex::byte(b'#')]),
    );
    g.set_token_modes(comment_start, &[php_mode]);
    let comment_text = g.skip(
        "php_line_comment_text",
        Regex::Bytes(vec![(0, 9), (11, 12), (14, 62), (64, 255)]).one_or_more(),
    );
    g.set_token_modes(comment_text, &[comment_mode]);
    let comment_question = g.skip("php_comment_question", Regex::byte(b'?'));
    g.set_token_modes(comment_question, &[comment_mode]);
    let comment_newline = g.skip(
        "php_comment_newline",
        Regex::choice([Regex::literal("\r\n"), Regex::bytes(b"\r\n")]),
    );
    g.set_token_modes(comment_newline, &[comment_mode]);
    let tag_boundary = g.terminal(
        "php_tag_whitespace",
        Regex::choice([Regex::literal("\r\n"), Regex::bytes(b" \t\r\n")]),
        false,
    );
    g.set_token_modes(tag_boundary, &[prefix_mode]);
    let inline_chunk = g.terminal(
        "inline_text_chunk",
        Regex::Bytes(vec![(0, b'<' - 1), (b'<' + 1, 255)]).one_or_more(),
        true,
    );
    let inline_less = g.terminal("inline_less_than", Regex::byte(b'<'), true);
    if php_only {
        g.set_token_modes(inline_less, &[]);
    } else {
        g.set_token_modes(inline_less, &[LexerMode::DEFAULT, prefix_mode]);
    }
    let invalid_tag_suffix = g.terminal(
        "inline_tag_suffix",
        Regex::Bytes(vec![(0, 8), (11, 12), (14, 31), (33, 59), (61, 255)]).one_or_more(),
        true,
    );
    g.set_token_modes(invalid_tag_suffix, &[prefix_mode]);
    let echo_open = g.terminal("echo_open_tag", Regex::literal("<?="), false);
    if php_only {
        g.set_token_modes(echo_open, &[]);
    } else {
        g.set_token_modes(echo_open, &[LexerMode::DEFAULT, prefix_mode]);
    }
    if php_only {
        g.set_token_modes(inline_chunk, &[]);
    }
    for (mode, token, target) in [
        (LexerMode::DEFAULT, open, prefix_mode),
        (prefix_mode, open, prefix_mode),
        (prefix_mode, tag_boundary, php_mode),
        (prefix_mode, invalid_tag_suffix, LexerMode::DEFAULT),
        (prefix_mode, inline_less, LexerMode::DEFAULT),
        (LexerMode::DEFAULT, echo_open, php_mode),
        (prefix_mode, echo_open, php_mode),
        (php_mode, close, LexerMode::DEFAULT),
        (comment_mode, close, LexerMode::DEFAULT),
        (php_mode, comment_start, comment_mode),
        (comment_mode, comment_newline, php_mode),
    ] {
        g.mode_action(
            mode,
            token,
            ModeAction {
                operation: asast_abi::MODE_SWITCH,
                target: target.id(),
            },
        );
    }

    let document = g.nonterminal("program", true);
    let optional_close = g.nonterminal("optional_close_tag", false);
    let php_open_tag = g.nonterminal("php_open_tag", true);
    let php_prefix = g.nonterminal("php_tag_prefix", true);
    let inline_text = g.nonterminal("inline_text", true);
    let php_close_tag = g.nonterminal("php_close_tag", true);
    let close_terminator = g.nonterminal("close_tag_terminator", true);
    let short_echo = g.nonterminal("short_echo_statement", true);
    let name = g.nonterminal("qualified_name", true);
    let name_tail = g.nonterminal("qualified_name_tail", false);
    let class_name = g.nonterminal("class_name", true);
    let name_list = g.nonterminal("name_list", false);
    let interface = g.nonterminal("interface_declaration", true);
    let items = g.nonterminal("statements", false);
    let item = g.nonterminal("statement", false);
    let function = g.nonterminal("function_declaration", true);
    let class = g.nonterminal("class_declaration", true);
    let enum_declaration = g.nonterminal("enum_declaration", true);
    let enum_type = g.nonterminal("enum_backing_type", true);
    let enum_members = g.nonterminal("enum_members", false);
    let enum_member = g.nonterminal("enum_member", false);
    let enum_case = g.nonterminal("enum_case", true);
    let members = g.nonterminal("class_members", false);
    let member = g.nonterminal("class_member", false);
    let method = g.nonterminal("method_declaration", true);
    let abstract_modifiers = g.nonterminal("abstract_method_modifiers", false);
    let property = g.nonterminal("property_declaration", true);
    let modifiers = g.nonterminal("modifiers", false);
    let visibility = g.nonterminal("visibility", false);
    let params = g.nonterminal("parameters", true);
    let plist = g.nonterminal("parameter_list", false);
    let param = g.nonterminal("parameter", true);
    let param_core = g.nonterminal("parameter_core", false);
    let ty = g.nonterminal("type", true);
    let return_ty = g.nonterminal("return_type", true);
    let intersection_ty = g.nonterminal("intersection_type", true);
    let atomic_ty = g.nonterminal("atomic_type", true);
    let type_tail = g.nonterminal("type_union_tail", false);
    let closure = g.nonterminal("anonymous_function", true);
    let arrow_function = g.nonterminal("arrow_function", true);
    let arrow_body = g.nonterminal("arrow_body", true);
    let yield_from_expression = g.nonterminal("yield_from_expression", true);
    let captures = g.nonterminal("closure_captures", false);
    let capture_list = g.nonterminal("capture_list", false);
    let capture = g.nonterminal("capture", false);
    let block = g.nonterminal("block", true);
    let stmt = g.nonterminal("statement_node", true);
    let include_expression = g.nonterminal("include_expression", true);
    let throw_expression = g.nonterminal("throw_expression", true);
    let foreach_pattern = g.nonterminal("foreach_binding_pattern", true);
    let foreach_patterns = g.nonterminal("foreach_binding_patterns", false);
    let foreach_binding = g.nonterminal("foreach_binding", true);
    let keyed_foreach_binding = g.nonterminal("keyed_foreach_binding", true);
    let yield_statement = g.nonterminal("yield_statement", true);
    let label_statement = g.nonterminal("label_statement", true);
    let goto_statement = g.nonterminal("goto_statement", true);
    let switch_statement = g.nonterminal("switch_statement", true);
    let switch_cases = g.nonterminal("switch_cases", false);
    let switch_case = g.nonterminal("switch_case", true);
    let loop_control = g.nonterminal("loop_control_statement", true);
    let static_local = g.nonterminal("static_local_declaration", true);
    let static_variables = g.nonterminal("static_variables", false);
    let static_variable = g.nonterminal("static_variable", true);
    let expr = g.nonterminal("expression", true);
    let assign = g.nonterminal("assignment_expression", true);
    let cond = g.nonterminal("conditional_expression", true);
    let lor = g.nonterminal("logical_or_expression", true);
    let land = g.nonterminal("logical_and_expression", true);
    let equality = g.nonterminal("equality_expression", true);
    let bitwise_or = g.nonterminal("bitwise_or_expression", true);
    let bitwise_xor = g.nonterminal("bitwise_xor_expression", true);
    let bitwise_and = g.nonterminal("bitwise_and_expression", true);
    let compare = g.nonterminal("comparison_expression", true);
    let logical_not = g.nonterminal("logical_not_expression", true);
    let instanceof = g.nonterminal("instanceof_expression", true);
    let instanceof_member = g.nonterminal("instanceof_member_class", true);
    let additive = g.nonterminal("additive_expression", true);
    let multiplicative = g.nonterminal("multiplicative_expression", true);
    let unary = g.nonterminal("unary_expression", true);
    let power_expression = g.nonterminal("power_expression", true);
    let postfix = g.nonterminal("postfix_expression", true);
    let nullsafe_member_access = g.nonterminal("nullsafe_member_access", true);
    let primary = g.nonterminal("primary_expression", true);
    let qualified_object_creation = g.nonterminal("qualified_object_creation", true);
    let args = g.nonterminal("arguments", true);
    let exprs = g.nonterminal("expression_list", false);
    let argument_list = g.nonterminal("argument_list", false);
    let argument = g.nonterminal("argument", true);
    let array = g.nonterminal("array_literal", true);
    let array_entry = g.nonterminal("array_entry", true);
    let array_entries = g.nonterminal("array_entries", false);
    let trait_decl = g.nonterminal("trait_declaration", true);
    let trait_use = g.nonterminal("trait_use", true);
    let trait_adaptations = g.nonterminal("trait_adaptations", false);
    let trait_adaptation = g.nonterminal("trait_adaptation", true);
    let import = g.nonterminal("import_declaration", true);
    let import_kind = g.nonterminal("import_kind", false);
    let elseif_clauses = g.nonterminal("elseif_clauses", false);
    let elseif_clause = g.nonterminal("elseif_clause", false);
    let method_name = g.nonterminal("method_name", false);
    let member_name = g.nonterminal("member_name", false);
    let variable_name = g.nonterminal("variable_name", false);
    let attributes = g.nonterminal("attribute_groups", false);
    let attribute_group = g.nonterminal("attribute_group", true);
    let attribute_list = g.nonterminal("attribute_list", false);
    let attribute = g.nonterminal("attribute", true);
    let attribute_args = g.nonterminal("attribute_arguments", true);
    let attribute_arg_list = g.nonterminal("attribute_argument_list", false);
    let attribute_arg = g.nonterminal("attribute_argument", true);
    let catch_clauses = g.nonterminal("catch_clauses", false);
    let catch_clause = g.nonterminal("catch_clause", true);
    let match_arms = g.nonterminal("match_arms", false);
    let match_arm_list = g.nonterminal("match_arm_list", false);
    let match_arm = g.nonterminal("match_arm", true);
    let match_conditions = g.nonterminal("match_conditions", false);
    let dynamic_object_creation = g.nonterminal("dynamic_object_creation", true);
    let increment_expression = g.nonterminal("increment_expression", true);
    let increment_target = g.nonterminal("increment_target", true);
    let for_exprs = g.nonterminal("for_expression_list", false);
    let assigned_operand = g.nonterminal("assigned_operand", true);
    let omitted_assignment = g.nonterminal("leading_omitted_assignment", true);
    let omitted_pattern = g.nonterminal("leading_omitted_pattern", true);
    let leading_holes = g.nonterminal("leading_omitted_slots", false);
    let omitted_bindings = g.nonterminal("leading_omitted_bindings", false);
    let reference_assignment = g.nonterminal("reference_assignment", true);
    let assignment_operator = g.nonterminal("assignment_operator", true);
    let open_unary = g.nonterminal("assignment_unary_expression", true);
    let open_instanceof = g.nonterminal("assignment_instanceof_expression", true);
    let open_not = g.nonterminal("assignment_logical_not_expression", true);
    let open_mul = g.nonterminal("assignment_multiplicative_expression", true);
    let open_add = g.nonterminal("assignment_additive_expression", true);
    let open_compare = g.nonterminal("assignment_comparison_expression", true);
    let open_equality = g.nonterminal("assignment_equality_expression", true);
    let open_bitwise_or = g.nonterminal("assignment_bitwise_or_expression", true);
    let open_bitwise_xor = g.nonterminal("assignment_bitwise_xor_expression", true);
    let open_bitwise_and = g.nonterminal("assignment_bitwise_and_expression", true);
    let open_land = g.nonterminal("assignment_logical_and_expression", true);
    let open_lor = g.nonterminal("assignment_logical_or_expression", true);

    g.production(method_name, [identifier]);
    g.production(member_name, [method_name]);
    for token in [public_kw, protected_kw, private_kw] {
        g.production(member_name, [token]);
    }
    g.production(variable_name, [identifier]);
    for &keyword in &include_keywords {
        g.production(method_name, [keyword]);
        g.production(variable_name, [keyword]);
        g.production(include_expression, [keyword, assign]);
    }
    for token in kw.iter().copied().chain([
        clone_kw,
        object_kw,
        do_kw,
        insteadof_kw,
        yield_kw,
        from_kw,
        enum_kw,
        case_kw,
        switch_kw,
        break_kw,
        continue_kw,
        goto_kw,
    ]) {
        if ![public_kw, protected_kw, private_kw].contains(&token) {
            g.production(method_name, [token]);
        }
        g.production(variable_name, [token]);
    }

    g.production(document, [items, optional_close]);
    g.production(optional_close, []);
    g.production(items, []);
    g.production(items, [items, item]);
    g.production(php_open_tag, [open, tag_boundary]);
    g.production(php_prefix, [open]);
    g.production(php_close_tag, [close]);
    g.production(close_terminator, [close]);
    for token in [inline_chunk, inline_less, invalid_tag_suffix] {
        g.production(inline_text, [token]);
    }
    for node in [php_open_tag, php_prefix, php_close_tag, inline_text] {
        g.production(item, [node]);
    }
    g.production(item, [function]);
    g.production(item, [attributes, function]);
    g.production(item, [class]);
    g.production(item, [attributes, class]);
    g.production(item, [enum_declaration]);
    g.production(item, [attributes, enum_declaration]);
    g.production(item, [interface]);
    g.production(item, [attributes, interface]);
    g.production(item, [trait_decl]);
    g.production(item, [attributes, trait_decl]);
    g.production(item, [import]);
    g.production(item, [namespace_kw, name, semi]);
    g.production(item, [namespace_kw, name, lb, items, rb]);
    g.production(import_kind, []);
    g.production(import_kind, [function_kw]);
    g.production(import_kind, [const_kw]);
    g.production(import, [use_kw, import_kind, name, semi]);
    g.production(import, [use_kw, import_kind, name, as_kw, identifier, semi]);
    g.production(item, [stmt]);
    g.production(function, [function_kw, identifier, lp, params, rp, block]);
    g.production(
        function,
        [
            function_kw,
            identifier,
            lp,
            params,
            rp,
            colon,
            return_ty,
            block,
        ],
    );
    for return_type in [vec![], vec![colon, return_ty]] {
        let mut signature = vec![function_kw, amp, identifier, lp, params, rp];
        signature.extend(return_type);
        signature.push(block);
        g.production(function, signature);
    }
    g.production(enum_type, [colon, int_kw]);
    g.production(enum_type, [colon, string_kw]);
    for backing in [vec![], vec![enum_type]] {
        for interfaces in [vec![], vec![implements_kw, name_list]] {
            let mut declaration = vec![enum_kw, identifier];
            declaration.extend_from_slice(&backing);
            declaration.extend_from_slice(&interfaces);
            declaration.extend([lb, enum_members, rb]);
            g.production(enum_declaration, declaration);
        }
    }
    g.production(enum_members, []);
    g.production(enum_members, [enum_members, enum_member]);
    g.production(enum_member, [enum_case]);
    g.production(enum_member, [attributes, enum_case]);
    g.production(enum_member, [method]);
    g.production(enum_member, [attributes, method]);
    g.production(enum_member, [trait_use]);
    g.production(
        enum_member,
        [modifiers, const_kw, identifier, eq, expr, semi],
    );
    g.production(enum_case, [case_kw, identifier, semi]);
    g.production(enum_case, [case_kw, identifier, eq, expr, semi]);
    for modifiers in [
        vec![],
        vec![abstract_kw],
        vec![final_kw],
        vec![readonly_kw],
        vec![abstract_kw, readonly_kw],
        vec![readonly_kw, abstract_kw],
        vec![final_kw, readonly_kw],
        vec![readonly_kw, final_kw],
    ] {
        for base in [vec![], vec![extends_kw, class_name]] {
            for interfaces in [vec![], vec![implements_kw, name_list]] {
                let mut declaration = modifiers.clone();
                declaration.extend([class_kw, identifier]);
                declaration.extend_from_slice(&base);
                declaration.extend_from_slice(&interfaces);
                declaration.extend([lb, members, rb]);
                g.production(class, declaration);
            }
        }
    }
    g.production(interface, [interface_kw, identifier, lb, members, rb]);
    g.production(
        interface,
        [
            interface_kw,
            identifier,
            extends_kw,
            name_list,
            lb,
            members,
            rb,
        ],
    );
    g.production(name, [identifier, name_tail]);
    g.production(name_tail, []);
    g.production(name_tail, [name_tail, namespace_separator, identifier]);
    g.production(class_name, [name]);
    g.production(class_name, [namespace_separator, name]);
    g.production(name_list, [class_name]);
    g.production(name_list, [name_list, comma, class_name]);
    g.production(members, []);
    g.production(members, [members, member]);
    g.production(member, [method]);
    g.production(member, [attributes, method]);
    g.production(member, [property]);
    g.production(member, [attributes, property]);
    g.production(member, [modifiers, const_kw, identifier, eq, expr, semi]);
    g.production(
        member,
        [
            modifiers, const_kw, identifier, eq, expr, comma, identifier, eq, expr, semi,
        ],
    );
    g.production(member, [trait_use]);
    g.production(trait_decl, [trait_kw, identifier, lb, members, rb]);
    g.production(trait_use, [use_kw, name_list, semi]);
    g.production(trait_use, [use_kw, name_list, lb, trait_adaptations, rb]);
    g.production(trait_use, [use_kw, name_list, lb, rb]);
    g.production(trait_adaptations, [trait_adaptation]);
    g.production(trait_adaptations, [trait_adaptations, trait_adaptation]);
    g.production(trait_adaptation, [method_name, as_kw, method_name, semi]);
    g.production(trait_adaptation, [method_name, as_kw, public_kw, semi]);
    g.production(trait_adaptation, [method_name, as_kw, protected_kw, semi]);
    g.production(trait_adaptation, [method_name, as_kw, private_kw, semi]);
    g.production(
        trait_adaptation,
        [name, scope, method_name, insteadof_kw, name_list, semi],
    );
    for modifier in [public_kw, protected_kw, private_kw] {
        g.production(
            trait_adaptation,
            [method_name, as_kw, modifier, method_name, semi],
        );
        g.production(
            trait_adaptation,
            [name, scope, method_name, as_kw, modifier, semi],
        );
        g.production(
            trait_adaptation,
            [name, scope, method_name, as_kw, modifier, method_name, semi],
        );
    }
    g.production(
        trait_adaptation,
        [name, scope, method_name, as_kw, method_name, semi],
    );
    g.production(attributes, [attribute_group]);
    g.production(attributes, [attributes, attribute_group]);
    g.production(attribute_group, [attribute_start, attribute_list, rs]);
    g.production(attribute_list, [attribute]);
    g.production(attribute_list, [attribute_list, comma, attribute]);
    g.production(attribute, [name]);
    g.production(attribute, [name, attribute_args]);
    g.production(attribute, [namespace_separator, name]);
    g.production(attribute, [namespace_separator, name, attribute_args]);
    g.production(attribute_args, [lp, rp]);
    g.production(attribute_args, [lp, attribute_arg_list, rp]);
    g.production(attribute_arg_list, [attribute_arg]);
    g.production(
        attribute_arg_list,
        [attribute_arg_list, comma, attribute_arg],
    );
    g.production(attribute_arg_list, [attribute_arg_list, comma]);
    g.production(attribute_arg, [bitwise_or]);
    g.production(attribute_arg, [identifier, colon, bitwise_or]);
    g.production(visibility, []);
    for v in [public_kw, protected_kw, private_kw] {
        g.production(visibility, [v]);
    }
    g.production(modifiers, [visibility]);
    g.production(modifiers, [modifiers, static_kw]);
    g.production(
        method,
        [modifiers, function_kw, member_name, lp, params, rp, block],
    );
    g.production(
        method,
        [modifiers, function_kw, member_name, lp, params, rp, semi],
    );
    for prefix in [[final_kw, public_kw], [public_kw, final_kw]] {
        for return_type in [vec![], vec![colon, return_ty]] {
            for ending in [block, semi] {
                let mut signature = prefix.to_vec();
                signature.extend([function_kw, member_name, lp, params, rp]);
                signature.extend_from_slice(&return_type);
                signature.push(ending);
                g.production(method, signature);
            }
        }
    }
    g.production(
        method,
        [
            modifiers,
            function_kw,
            member_name,
            lp,
            params,
            rp,
            colon,
            return_ty,
            semi,
        ],
    );
    g.production(
        method,
        [
            modifiers,
            function_kw,
            member_name,
            lp,
            params,
            rp,
            colon,
            return_ty,
            block,
        ],
    );
    for prefix in [
        vec![abstract_kw],
        vec![abstract_kw, public_kw],
        vec![abstract_kw, protected_kw],
        vec![abstract_kw, static_kw],
    ] {
        g.production(abstract_modifiers, prefix);
    }
    for visibility in [public_kw, protected_kw] {
        for prefix in [
            [abstract_kw, visibility, static_kw],
            [abstract_kw, static_kw, visibility],
        ] {
            g.production(abstract_modifiers, prefix);
        }
    }
    for return_type in [vec![], vec![colon, return_ty]] {
        let mut signature = vec![abstract_modifiers, function_kw, member_name, lp, params, rp];
        signature.extend(return_type);
        signature.push(semi);
        g.production(method, signature);
    }
    for (prefix, endings) in [
        (modifiers, &[block, semi][..]),
        (abstract_modifiers, &[semi][..]),
    ] {
        for return_type in [vec![], vec![colon, return_ty]] {
            for &ending in endings {
                let mut signature = vec![prefix, function_kw, amp, member_name, lp, params, rp];
                signature.extend_from_slice(&return_type);
                signature.push(ending);
                g.production(method, signature);
            }
        }
    }
    g.production(property, [modifiers, dollar, variable_name, semi]);
    g.production(property, [modifiers, dollar, variable_name, eq, expr, semi]);
    g.production(property, [modifiers, ty, dollar, variable_name, semi]);
    g.production(
        property,
        [modifiers, ty, dollar, variable_name, eq, expr, semi],
    );
    g.production(
        property,
        [modifiers, readonly_kw, ty, dollar, variable_name, semi],
    );
    g.production(
        property,
        [
            modifiers,
            readonly_kw,
            ty,
            dollar,
            variable_name,
            eq,
            expr,
            semi,
        ],
    );
    g.production(params, []);
    g.production(params, [plist]);
    g.production(plist, [param]);
    g.production(plist, [plist, comma, param]);
    g.production(plist, [plist, comma]);
    g.production(param, [param_core]);
    g.production(param, [attributes, param_core]);
    g.production(param_core, [dollar, variable_name]);
    g.production(param_core, [ellipsis, dollar, variable_name]);
    g.production(param_core, [ty, dollar, variable_name]);
    g.production(param_core, [ty, ellipsis, dollar, variable_name]);
    g.production(param_core, [amp, dollar, variable_name]);
    g.production(param_core, [ty, amp, dollar, variable_name]);
    g.production(param_core, [amp, ellipsis, dollar, variable_name]);
    g.production(param_core, [ty, amp, ellipsis, dollar, variable_name]);
    g.production(param_core, [amp, dollar, variable_name, eq, expr]);
    g.production(param_core, [ty, amp, dollar, variable_name, eq, expr]);
    g.production(param_core, [dollar, variable_name, eq, expr]);
    g.production(param_core, [ty, dollar, variable_name, eq, expr]);
    for modifier in [public_kw, protected_kw, private_kw] {
        for reference in [vec![], vec![amp]] {
            for default in [vec![], vec![eq, expr]] {
                for prefix in [vec![modifier], vec![modifier, ty]] {
                    let mut parameter = prefix;
                    parameter.extend(&reference);
                    parameter.extend([dollar, variable_name]);
                    parameter.extend(&default);
                    g.production(param_core, parameter);
                }
            }
        }
        for prefix in [[modifier, readonly_kw], [readonly_kw, modifier]] {
            for default in [vec![], vec![eq, expr]] {
                let mut parameter = prefix.to_vec();
                parameter.extend([ty, dollar, variable_name]);
                parameter.extend(default);
                g.production(param_core, parameter);
            }
        }
    }
    for t in [
        int_kw, float_kw, string_kw, bool_kw, void_kw, array_kw, null_kw, object_kw, false_kw,
        true_kw,
    ] {
        g.production(atomic_ty, [t]);
    }
    g.production(atomic_ty, [name]);
    g.production(atomic_ty, [namespace_separator, name]);
    g.production(ty, [atomic_ty, type_tail]);
    g.production(ty, [question, atomic_ty]);
    g.production(type_tail, []);
    g.production(type_tail, [pipe, atomic_ty, type_tail]);
    g.production(return_ty, [ty]);
    g.production(return_ty, [intersection_ty]);
    g.production(return_ty, [static_kw]);
    g.production(intersection_ty, [class_name, amp, class_name]);
    g.production(intersection_ty, [intersection_ty, amp, class_name]);
    g.production(block, [lb, items, rb]);
    g.production(stmt, [block]);
    g.production(stmt, [yield_statement]);
    g.production(stmt, [label_statement]);
    g.production(stmt, [goto_statement]);
    g.production(label_statement, [identifier, colon]);
    g.production(goto_statement, [goto_kw, identifier, semi]);
    g.production(yield_statement, [yield_kw, semi]);
    g.production(yield_statement, [yield_kw, expr, semi]);
    g.production(yield_statement, [yield_kw, expr, fat_arrow, expr, semi]);
    g.production(yield_statement, [yield_kw, from_kw, expr, semi]);
    g.production(stmt, [expr, semi]);
    g.production(stmt, [return_kw, semi]);
    g.production(stmt, [return_kw, expr, semi]);
    g.production(stmt, [echo_kw, exprs, semi]);
    g.production(stmt, [expr, close_terminator]);
    g.production(stmt, [return_kw, close_terminator]);
    g.production(stmt, [return_kw, expr, close_terminator]);
    g.production(stmt, [echo_kw, exprs, close_terminator]);
    g.production(stmt, [short_echo]);
    g.production(short_echo, [echo_open, exprs, semi]);
    g.production(short_echo, [echo_open, exprs, close_terminator]);
    g.production(stmt, [static_local]);
    g.production(static_local, [static_kw, static_variables, semi]);
    g.production(static_variables, [static_variable]);
    g.production(static_variables, [static_variables, comma, static_variable]);
    g.production(static_variable, [dollar, variable_name]);
    g.production(static_variable, [dollar, variable_name, eq, expr]);
    g.production(stmt, [loop_control]);
    for keyword in [break_kw, continue_kw] {
        g.production(loop_control, [keyword, semi]);
        g.production(loop_control, [keyword, integer, semi]);
        g.production(loop_control, [keyword, lp, integer, rp, semi]);
    }
    g.production(stmt, [switch_statement]);
    g.production(
        switch_statement,
        [switch_kw, lp, expr, rp, lb, switch_cases, rb],
    );
    g.production(switch_cases, []);
    g.production(switch_cases, [switch_cases, switch_case]);
    for separator in [colon, semi] {
        g.production(switch_case, [case_kw, expr, separator, items]);
        g.production(switch_case, [default_kw, separator, items]);
    }
    g.production(stmt, [try_kw, block, catch_clauses]);
    g.production(stmt, [try_kw, block, finally_kw, block]);
    g.production(stmt, [try_kw, block, catch_clauses, finally_kw, block]);
    g.production(catch_clauses, [catch_clause]);
    g.production(catch_clauses, [catch_clauses, catch_clause]);
    g.production(
        catch_clause,
        [catch_kw, lp, ty, dollar, variable_name, rp, block],
    );
    g.production(catch_clause, [catch_kw, lp, ty, rp, block]);
    g.production(stmt, [if_kw, lp, expr, rp, block]);
    g.production(stmt, [if_kw, lp, expr, rp, block, else_kw, block]);
    g.production(elseif_clauses, [elseif_clause]);
    g.production(elseif_clauses, [elseif_clauses, elseif_clause]);
    g.production(elseif_clause, [elseif_kw, lp, expr, rp, block]);
    g.production(stmt, [if_kw, lp, expr, rp, block, elseif_clauses]);
    g.production(
        stmt,
        [if_kw, lp, expr, rp, block, elseif_clauses, else_kw, block],
    );
    g.production(stmt, [while_kw, lp, expr, rp, stmt]);
    g.production(stmt, [do_kw, stmt, while_kw, lp, expr, rp, semi]);
    g.production(for_exprs, []);
    g.production(for_exprs, [exprs]);
    g.production(
        stmt,
        [
            for_kw, lp, for_exprs, semi, for_exprs, semi, for_exprs, rp, stmt,
        ],
    );
    g.production(
        stmt,
        [foreach_kw, lp, expr, as_kw, dollar, variable_name, rp, stmt],
    );
    g.production(
        stmt,
        [
            foreach_kw,
            lp,
            expr,
            as_kw,
            amp,
            dollar,
            variable_name,
            rp,
            stmt,
        ],
    );
    g.production(
        stmt,
        [
            foreach_kw,
            lp,
            expr,
            as_kw,
            dollar,
            variable_name,
            fat_arrow,
            dollar,
            variable_name,
            rp,
            stmt,
        ],
    );
    g.production(
        stmt,
        [
            foreach_kw,
            lp,
            expr,
            as_kw,
            dollar,
            variable_name,
            fat_arrow,
            amp,
            dollar,
            variable_name,
            rp,
            stmt,
        ],
    );
    g.production(expr, [assign]);
    g.production(
        stmt,
        [foreach_kw, lp, expr, as_kw, foreach_pattern, rp, stmt],
    );
    g.production(
        stmt,
        [
            foreach_kw,
            lp,
            expr,
            as_kw,
            dollar,
            variable_name,
            fat_arrow,
            foreach_pattern,
            rp,
            stmt,
        ],
    );
    g.production(foreach_pattern, [ls, foreach_patterns, rs]);
    g.production(foreach_pattern, [ls, foreach_patterns, comma, rs]);
    g.production(foreach_patterns, [foreach_binding]);
    g.production(foreach_patterns, [foreach_patterns, comma, foreach_binding]);
    g.production(foreach_binding, [dollar, variable_name]);
    g.production(foreach_binding, [amp, dollar, variable_name]);
    g.production(foreach_binding, [foreach_pattern]);
    g.production(foreach_binding, [keyed_foreach_binding]);
    for key in [single, double, integer] {
        g.production(
            keyed_foreach_binding,
            [key, fat_arrow, dollar, variable_name],
        );
        g.production(
            keyed_foreach_binding,
            [key, fat_arrow, amp, dollar, variable_name],
        );
        g.production(keyed_foreach_binding, [key, fat_arrow, foreach_pattern]);
    }
    g.production(assign, [cond]);
    g.production(assign, [open_lor]);
    g.production(assign, [omitted_assignment]);
    g.production(omitted_assignment, [omitted_pattern, eq, assign]);
    g.production(omitted_pattern, [ls, leading_holes, omitted_bindings, rs]);
    g.production(
        omitted_pattern,
        [ls, leading_holes, omitted_bindings, comma, rs],
    );
    g.production(leading_holes, [comma]);
    g.production(leading_holes, [leading_holes, comma]);
    g.production(omitted_bindings, [dollar, variable_name]);
    g.production(
        omitted_bindings,
        [omitted_bindings, comma, dollar, variable_name],
    );
    g.production(assigned_operand, [postfix, assignment_operator, assign]);
    g.production(assigned_operand, [reference_assignment]);
    g.production(assigned_operand, [include_expression]);
    g.production(assigned_operand, [throw_expression]);
    g.production(throw_expression, [throw_kw, assign]);
    g.production(reference_assignment, [postfix, eq, amp, increment_target]);
    for op in [
        eq,
        add_eq,
        sub_eq,
        coalesce_eq,
        concat_eq,
        mul_eq,
        div_eq,
        rem_eq,
        and_eq,
        or_eq,
        xor_eq,
        power_eq,
    ] {
        g.production(assignment_operator, [op]);
    }
    // These rules carry an assignment only through the rightmost operand.
    g.production(open_unary, [assigned_operand]);
    for op in [plus, minus, at, clone_kw] {
        g.production(open_unary, [op, open_unary]);
    }
    for cast in [int_kw, float_kw, string_kw, bool_kw, array_kw, object_kw] {
        g.production(open_unary, [lp, cast, rp, open_unary]);
    }
    g.production(open_instanceof, [open_unary]);
    g.production(open_not, [open_instanceof]);
    g.production(open_not, [bang, open_not]);
    for (open, closed, next, operators) in [
        (
            open_mul,
            multiplicative,
            open_not,
            &[star, slash, percent][..],
        ),
        (open_add, additive, open_mul, &[plus, minus, dot][..]),
        (open_compare, compare, open_add, &[lt, gt, le, ge][..]),
        (
            open_equality,
            equality,
            open_compare,
            &[eqeq, ne, strict_eq, strict_ne, spaceship][..],
        ),
        (open_bitwise_and, bitwise_and, open_equality, &[amp][..]),
        (
            open_bitwise_xor,
            bitwise_xor,
            open_bitwise_and,
            &[caret][..],
        ),
        (open_bitwise_or, bitwise_or, open_bitwise_xor, &[pipe][..]),
        (open_land, land, open_bitwise_or, &[andand][..]),
        (open_lor, lor, open_land, &[oror][..]),
    ] {
        g.production(open, [next]);
        for op in operators {
            g.production(open, [closed, *op, next]);
        }
    }
    g.production(assign, [arrow_function]);
    g.production(arrow_body, [assign]);
    g.production(arrow_body, [yield_from_expression]);
    g.production(yield_from_expression, [yield_kw, from_kw, assign]);
    g.production(
        arrow_function,
        [fn_kw, lp, params, rp, fat_arrow, arrow_body],
    );
    g.production(assign, [lor, coalesce, open_lor]);
    g.production(assign, [lor, question, colon, open_lor]);
    g.production(assign, [lor, question, expr, colon, open_lor]);
    g.production(assign, [lor, coalesce, arrow_function]);
    g.production(assign, [lor, question, colon, arrow_function]);
    g.production(assign, [lor, question, expr, colon, arrow_function]);
    g.production(
        arrow_function,
        [static_kw, fn_kw, lp, params, rp, fat_arrow, arrow_body],
    );
    g.production(
        arrow_function,
        [
            fn_kw, lp, params, rp, colon, return_ty, fat_arrow, arrow_body,
        ],
    );
    g.production(
        arrow_function,
        [
            static_kw, fn_kw, lp, params, rp, colon, return_ty, fat_arrow, arrow_body,
        ],
    );
    g.production(cond, [lor]);
    g.production(cond, [lor, question, expr, colon, cond]);
    g.production(lor, [land]);
    g.production(lor, [lor, oror, land]);
    g.production(land, [bitwise_or]);
    g.production(land, [land, andand, bitwise_or]);
    g.production(bitwise_or, [bitwise_xor]);
    g.production(bitwise_or, [bitwise_or, pipe, bitwise_xor]);
    g.production(bitwise_xor, [bitwise_and]);
    g.production(bitwise_xor, [bitwise_xor, caret, bitwise_and]);
    g.production(bitwise_and, [equality]);
    g.production(bitwise_and, [bitwise_and, amp, equality]);
    g.production(equality, [compare]);
    g.production(equality, [equality, eqeq, compare]);
    g.production(equality, [equality, ne, compare]);
    g.production(equality, [equality, strict_eq, compare]);
    g.production(equality, [equality, strict_ne, compare]);
    g.production(equality, [equality, spaceship, compare]);
    g.production(cond, [lor, coalesce, cond]);
    g.production(cond, [lor, question, colon, cond]);
    g.production(compare, [additive]);
    g.production(instanceof, [unary]);
    g.production(instanceof, [instanceof, instanceof_kw, name]);
    g.production(instanceof, [instanceof, instanceof_kw, static_kw]);
    g.production(
        instanceof,
        [instanceof, instanceof_kw, dollar, variable_name],
    );
    g.production(
        instanceof,
        [instanceof, instanceof_kw, namespace_separator, name],
    );
    g.production(instanceof, [instanceof, instanceof_kw, lp, expr, rp]);
    g.production(instanceof, [instanceof, instanceof_kw, instanceof_member]);
    g.production(
        instanceof_member,
        [dollar, variable_name, arrow, member_name],
    );
    g.production(instanceof_member, [instanceof_member, arrow, member_name]);
    g.production(logical_not, [instanceof]);
    g.production(logical_not, [bang, logical_not]);
    for op in [lt, gt, le, ge] {
        g.production(compare, [compare, op, additive]);
    }
    g.production(additive, [multiplicative]);
    for op in [plus, minus, dot] {
        g.production(additive, [additive, op, multiplicative]);
    }
    g.production(multiplicative, [logical_not]);
    for op in [star, slash, percent] {
        g.production(multiplicative, [multiplicative, op, logical_not]);
    }
    g.production(unary, [postfix]);
    g.production(unary, [power_expression]);
    g.production(power_expression, [postfix, power, unary]);
    for op in [plus, minus, at] {
        g.production(unary, [op, unary]);
    }
    let clone_expression = g.nonterminal("clone_expression", true);
    g.production(clone_expression, [clone_kw, postfix]);
    g.production(unary, [clone_expression]);
    g.production(unary, [increment_expression]);
    for op in [increment, decrement] {
        g.production(increment_expression, [op, increment_target]);
        g.production(increment_expression, [increment_target, op]);
    }
    g.production(increment_target, [dollar, variable_name]);
    g.production(increment_target, [postfix, arrow, member_name]);
    g.production(increment_target, [postfix, arrow, dollar, variable_name]);
    g.production(increment_target, [postfix, arrow, lb, expr, rb]);
    g.production(increment_target, [postfix, scope, dollar, variable_name]);
    g.production(increment_target, [static_kw, scope, dollar, variable_name]);
    g.production(increment_target, [postfix, ls, expr, rs]);
    for cast in [int_kw, float_kw, string_kw, bool_kw, array_kw, object_kw] {
        g.production(unary, [lp, cast, rp, unary]);
    }
    g.production(postfix, [primary]);
    // Both forms retain the same postfix operations after their variable head.
    for context in [postfix, interpolated_postfix] {
        g.production(context, [context, args]);
        g.production(context, [context, arrow, member_name]);
        g.production(context, [context, arrow, dollar, variable_name]);
        g.production(context, [context, arrow, lb, expr, rb]);
        g.production(context, [context, ls, expr, rs]);
    }
    g.production(postfix, [nullsafe_member_access]);
    g.production(
        nullsafe_member_access,
        [postfix, nullsafe_arrow, member_name],
    );
    g.production(
        nullsafe_member_access,
        [postfix, nullsafe_arrow, dollar, variable_name],
    );
    g.production(
        nullsafe_member_access,
        [postfix, nullsafe_arrow, lb, expr, rb],
    );
    g.production(postfix, [postfix, scope, dollar, variable_name]);
    g.production(postfix, [postfix, scope, member_name]);
    g.production(postfix, [postfix, scope, lb, expr, rb]);
    g.production(postfix, [static_kw, scope, member_name]);
    g.production(postfix, [static_kw, scope, dollar, variable_name]);
    g.production(postfix, [static_kw, scope, lb, expr, rb]);
    g.production(postfix, [postfix, ls, rs]);
    g.production(primary, [dollar, variable_name]);
    g.production(primary, [name]);
    g.production(primary, [namespace_separator, name]);
    g.production(primary, [integer]);
    g.production(primary, [float]);
    g.production(primary, [single]);
    g.production(primary, [double]);
    g.production(primary, [nowdoc]);
    g.production(primary, [heredoc]);
    g.production(interpolated_postfix, [variable_name]);
    g.production(
        heredoc_interpolation,
        [interpolation_start, interpolated_postfix, rb],
    );
    g.production(primary, [true_kw]);
    g.production(primary, [false_kw]);
    g.production(primary, [null_kw]);
    g.production(primary, [new_kw, name]);
    g.production(primary, [qualified_object_creation]);
    g.production(
        qualified_object_creation,
        [new_kw, namespace_separator, name],
    );
    g.production(dynamic_object_creation, [new_kw, dollar, variable_name]);
    g.production(dynamic_object_creation, [new_kw, lp, expr, rp]);
    g.production(primary, [dynamic_object_creation]);
    for prefix in [vec![new_kw], vec![new_kw, attributes]] {
        for constructor in [vec![], vec![args]] {
            for base in [vec![], vec![extends_kw, class_name]] {
                for interfaces in [vec![], vec![implements_kw, name_list]] {
                    let mut anonymous_class = prefix.clone();
                    anonymous_class.push(class_kw);
                    anonymous_class.extend(&constructor);
                    anonymous_class.extend(&base);
                    anonymous_class.extend(&interfaces);
                    anonymous_class.extend([lb, members, rb]);
                    g.production(primary, anonymous_class);
                }
            }
        }
    }
    g.production(primary, [match_kw, lp, expr, rp, lb, match_arms, rb]);
    g.production(match_arms, [match_arm_list]);
    g.production(match_arms, []);
    g.production(match_arm_list, [match_arm]);
    g.production(match_arm_list, [match_arm_list, comma, match_arm]);
    g.production(match_arm_list, [match_arm_list, comma]);
    g.production(match_arm, [match_conditions, fat_arrow, expr]);
    g.production(match_arm, [default_kw, fat_arrow, expr]);
    g.production(match_conditions, [expr]);
    g.production(match_conditions, [match_conditions, comma, expr]);
    g.production(primary, [new_kw, static_kw]);
    g.production(primary, [lp, expr, rp]);
    g.production(primary, [array]);
    g.production(primary, [closure]);
    g.production(closure, [function_kw, lp, params, rp, captures, block]);
    g.production(closure, [function_kw, amp, lp, params, rp, captures, block]);
    g.production(
        closure,
        [
            function_kw,
            lp,
            params,
            rp,
            captures,
            colon,
            return_ty,
            block,
        ],
    );
    g.production(
        closure,
        [
            function_kw,
            amp,
            lp,
            params,
            rp,
            captures,
            colon,
            return_ty,
            block,
        ],
    );
    g.production(
        closure,
        [static_kw, function_kw, lp, params, rp, captures, block],
    );
    g.production(
        closure,
        [static_kw, function_kw, amp, lp, params, rp, captures, block],
    );
    g.production(
        closure,
        [
            static_kw,
            function_kw,
            lp,
            params,
            rp,
            captures,
            colon,
            return_ty,
            block,
        ],
    );
    g.production(
        closure,
        [
            static_kw,
            function_kw,
            amp,
            lp,
            params,
            rp,
            captures,
            colon,
            return_ty,
            block,
        ],
    );
    g.production(captures, []);
    g.production(captures, [use_kw, lp, capture_list, rp]);
    g.production(capture_list, [capture]);
    g.production(capture_list, [capture_list, comma, capture]);
    g.production(capture_list, [capture_list, comma]);
    g.production(capture, [dollar, variable_name]);
    g.production(capture, [amp, dollar, variable_name]);
    g.production(array, [ls, rs]);
    g.production(array, [ls, array_entries, rs]);
    g.production(array_entries, [array_entry]);
    g.production(array_entries, [array_entries, comma, array_entry]);
    g.production(array_entries, [array_entries, comma]);
    g.production(array_entry, [expr]);
    g.production(array_entry, [expr, fat_arrow, expr]);
    g.production(array_entry, [expr, fat_arrow, amp, increment_target]);
    g.production(array_entry, [ellipsis, expr]);
    g.production(exprs, [expr]);
    g.production(exprs, [exprs, comma, expr]);
    g.production(exprs, [exprs, comma]);
    g.production(args, [lp, rp]);
    g.production(args, [lp, argument_list, rp]);
    g.production(args, [lp, ellipsis, rp]);
    g.production(argument_list, [argument]);
    g.production(argument_list, [argument_list, comma, argument]);
    g.production(argument_list, [argument_list, comma]);
    g.production(argument, [expr]);
    g.production(argument, [ellipsis, expr]);
    g.production(argument, [member_name, colon, expr]);
    g.production(argument, [member_name, colon, ellipsis, expr]);
    g.start(document);
    let _ = (
        tokens,
        new_kw,
        pipe,
        variable,
        try_kw,
        catch_kw,
        match_kw,
        readonly_kw,
    );
    g.compile()
}

fn ident() -> Regex {
    let head = Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::byte(b'_'),
    ]);
    Regex::sequence([
        head.clone(),
        Regex::choice([head, Regex::range(b'0', b'9')]).zero_or_more(),
    ])
}

fn quoted(quote: u8) -> Regex {
    let escaped = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::Bytes((0u16..=255).map(|b| (b as u8, b as u8)).collect()),
    ]);
    let mut ranges = Vec::new();
    let excluded = [quote, b'\\'];
    let mut start = 1u16;
    for byte in 1..=256u16 {
        if byte == 256 || excluded.contains(&(byte as u8)) {
            if start < byte {
                ranges.push((start as u8, (byte - 1) as u8));
            }
            start = byte + 1;
        }
    }
    Regex::sequence([
        Regex::byte(quote),
        Regex::choice([escaped, Regex::Bytes(ranges)]).zero_or_more(),
        Regex::byte(quote),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_immutable_tables_with_named_nodes() {
        let tables = grammar();
        assert!(std::ptr::eq(tables, grammar()));
        assert_eq!(tables.abi_version, asast_abi::MODE_ABI_VERSION);
        assert!(tables.state_count > 0);
        eprintln!("PHP LR states: {}", tables.state_count);
        let names = unsafe {
            std::slice::from_raw_parts(tables.symbol_names, tables.symbol_count as usize)
        };
        let found: Vec<String> = names
            .iter()
            .map(|n| unsafe {
                String::from_utf8_lossy(std::slice::from_raw_parts(n.data, n.len)).into_owned()
            })
            .collect();
        for name in [
            "program",
            "function_declaration",
            "class_declaration",
            "statement_node",
            "expression",
            "array_literal",
            "attribute",
            "bitwise_or_expression",
            "catch_clause",
            "match_arm",
            "for_expression_list",
            "assigned_operand",
            "assignment_operator",
            "assignment_logical_and_expression",
            "trait_adaptations",
            "trait_adaptation",
            "nullsafe_member_access",
            "qualified_object_creation",
            "keyword_insteadof",
            "switch_statement",
            "switch_case",
            "loop_control_statement",
            "bitwise_and_expression",
            "bitwise_xor_expression",
            "static_local_declaration",
            "leading_omitted_assignment",
            "leading_omitted_pattern",
            "reference_assignment",
            "include_expression",
            "throw_expression",
            "keyed_foreach_binding",
            "power_expression",
            "heredoc",
            "heredoc_body",
            "heredoc_part",
            "heredoc_interpolation",
            "heredoc_postfix_expression",
        ] {
            assert!(
                found.iter().any(|n| n == name),
                "missing named syntax node {name}"
            );
        }
    }

    #[test]
    fn framework_fixture_contains_structured_control_and_constructor_nodes() {
        let names = unsafe {
            std::slice::from_raw_parts(grammar().symbol_names, grammar().symbol_count as usize)
        };
        let found: Vec<String> = names
            .iter()
            .map(|n| unsafe {
                String::from_utf8_lossy(std::slice::from_raw_parts(n.data, n.len)).into_owned()
            })
            .collect();
        for name in [
            "match_arm",
            "catch_clause",
            "dynamic_object_creation",
            "increment_expression",
            "clone_expression",
        ] {
            assert!(found.iter().any(|node| node == name), "missing {name}");
        }
    }

    #[test]
    fn new_php_forms_have_expected_production_arities() {
        let tables = grammar();
        let names = unsafe {
            std::slice::from_raw_parts(tables.symbol_names, tables.symbol_count as usize)
        };
        let symbol = |wanted: &str| {
            names
                .iter()
                .position(|name| unsafe {
                    std::str::from_utf8(std::slice::from_raw_parts(name.data, name.len)).unwrap()
                        == wanted
                })
                .unwrap() as u32
        };
        let productions = unsafe {
            std::slice::from_raw_parts(tables.productions, tables.production_count as usize)
        };
        for (node, arity) in [
            ("trait_adaptation", 4),
            ("trait_adaptation", 5),
            ("trait_adaptation", 6),
            ("trait_adaptation", 7),
            ("trait_use", 4),
            ("nullsafe_member_access", 3),
            ("nullsafe_member_access", 4),
            ("qualified_object_creation", 3),
        ] {
            assert!(
                productions
                    .iter()
                    .any(|production| production.lhs == symbol(node) && production.rhs_len == arity),
                "missing {node} production with arity {arity}"
            );
        }
    }
}
