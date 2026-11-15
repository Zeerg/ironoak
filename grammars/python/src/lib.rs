//! A practical Python syntax subset for the table-driven assembly parser.
//!
//! The assembly runtime supplies layout tokens and preserves source spans.
//! Newline, indent, and dedent have zero-width forms; delimiter flags suppress physical line layout.
//! Identifiers use ASCII. Strings accept UTF-8 bytes and common short escapes.
//! This is not a complete Python grammar.

use std::sync::OnceLock;

use asast_abi::{Grammar, MODE_CLOSE, MODE_POP, MODE_PUSH, ModeAction, ModeGrammar};
use asast_grammar::{GrammarBuilder, LexerMode, Limits, OwnedGrammar, Regex};

/// Returns immutable tables that remain valid for the life of the process.
pub fn grammar() -> &'static Grammar {
    &mode_grammar().common
}

/// Returns Python's immutable lexer-mode and layout grammar tables.
pub fn mode_grammar() -> &'static ModeGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES
        .get_or_init(build)
        .as_mode_abi()
        .expect("Python f-strings use lexer modes")
}

fn build() -> OwnedGrammar {
    let mut b = GrammarBuilder::new();
    b.limits(Limits {
        max_lr_items: 4_000_000,
        ..Limits::default()
    });
    const NEWLINE_FLAG: u32 = 4;
    const INDENT_FLAG: u32 = 8;
    const DEDENT_FLAG: u32 = 16;
    const OPEN_DELIMITER_FLAG: u32 = 32;
    const CLOSE_DELIMITER_FLAG: u32 = 64;
    let (nl, indent, dedent) = (NEWLINE_FLAG, INDENT_FLAG, DEDENT_FLAG);
    let newline = b.terminal(
        "NEWLINE",
        Regex::sequence([Regex::byte(b'\r').optional(), Regex::byte(b'\n')]),
        false,
    );
    b.set_symbol_flags(newline, nl);
    let ftext_mode = b.lexer_mode("fstring_text");
    let fsingle_mode = b.lexer_mode("fstring_single_text");
    let fexpr_mode = b.lexer_mode("fstring_expression");
    let ind = b.terminal("INDENT", Regex::Bytes(vec![]), false);
    b.set_symbol_flags(ind, indent);
    let ded = b.terminal("DEDENT", Regex::Bytes(vec![]), false);
    b.set_symbol_flags(ded, dedent);
    b.skip("space", Regex::byte(b' ').one_or_more());
    b.skip("continuation", Regex::literal("\\\n"));
    b.skip(
        "comment",
        Regex::sequence([
            Regex::byte(b'#'),
            Regex::choice([Regex::range(0x00, 0x09), Regex::range(0x0b, 0xff)]).zero_or_more(),
        ]),
    );

    let word = |b: &mut GrammarBuilder, name: &str, text: &str| {
        b.terminal(name, Regex::literal(text), false)
    };
    let punct = |b: &mut GrammarBuilder, text: &str| b.terminal(text, Regex::literal(text), false);
    let kw = |b: &mut GrammarBuilder, text: &str| word(b, text, text);
    let (
        kdef,
        kclass,
        kif,
        kelif,
        kelse,
        kwhile,
        kfor,
        kin,
        kreturn,
        klambda,
        kpass,
        kbreak,
        kcontinue,
        kraise,
        kassert,
        kimport,
        kfrom,
        kas,
        knot,
        kand,
        kor,
        ktrue,
        kfalse,
        knone,
        kasync,
        kawait,
        kwith,
        ktry,
        kexcept,
        kfinally,
        kis,
        kyield,
    ) = (
        kw(&mut b, "def"),
        kw(&mut b, "class"),
        kw(&mut b, "if"),
        kw(&mut b, "elif"),
        kw(&mut b, "else"),
        kw(&mut b, "while"),
        kw(&mut b, "for"),
        kw(&mut b, "in"),
        kw(&mut b, "return"),
        kw(&mut b, "lambda"),
        kw(&mut b, "pass"),
        kw(&mut b, "break"),
        kw(&mut b, "continue"),
        kw(&mut b, "raise"),
        kw(&mut b, "assert"),
        kw(&mut b, "import"),
        kw(&mut b, "from"),
        kw(&mut b, "as"),
        kw(&mut b, "not"),
        kw(&mut b, "and"),
        kw(&mut b, "or"),
        kw(&mut b, "True"),
        kw(&mut b, "False"),
        kw(&mut b, "None"),
        kw(&mut b, "async"),
        kw(&mut b, "await"),
        kw(&mut b, "with"),
        kw(&mut b, "try"),
        kw(&mut b, "except"),
        kw(&mut b, "finally"),
        kw(&mut b, "is"),
        kw(&mut b, "yield"),
    );
    let kdel = kw(&mut b, "del");
    let id = b.terminal("identifier", ident(), true);
    let number = b.terminal("number", number_pattern(), true);
    let string = b.terminal("string", string_pattern(), true);
    let bytes_string = b.terminal("bytes_string", bytes_string_pattern(), true);
    let fstart_double = b.terminal(
        "fstring_double_start",
        Regex::choice([Regex::literal("f\""), Regex::literal("F\"")]),
        false,
    );
    let fend_double = b.terminal("fstring_double_end", Regex::literal("\""), false);
    let fstart_single = b.terminal(
        "fstring_single_start",
        Regex::choice([Regex::literal("f'"), Regex::literal("F'")]),
        false,
    );
    let fend_single = b.terminal("fstring_single_end", Regex::literal("'"), false);
    let ftext_double = b.terminal("fstring_double_text", fstring_text(b'\"'), true);
    let ftext_single = b.terminal("fstring_single_text", fstring_text(b'\''), true);
    let fbrace_escape = b.terminal(
        "fstring_escaped_brace",
        Regex::choice([Regex::literal("{{"), Regex::literal("}}")]),
        true,
    );
    let fconversion = b.terminal(
        "fstring_conversion",
        Regex::choice([
            Regex::literal("!r"),
            Regex::literal("!s"),
            Regex::literal("!a"),
        ]),
        false,
    );
    let fopen = b.terminal("fstring_field_open", Regex::literal("{"), false);
    let lpar = punct(&mut b, "(");
    let rpar = punct(&mut b, ")");
    let lbr = punct(&mut b, "[");
    let rbr = punct(&mut b, "]");
    let lcurly = punct(&mut b, "{");
    let rcurly = punct(&mut b, "}");
    for (s, f) in [
        (lpar, OPEN_DELIMITER_FLAG),
        (lbr, OPEN_DELIMITER_FLAG),
        (lcurly, OPEN_DELIMITER_FLAG),
        (rpar, CLOSE_DELIMITER_FLAG),
        (rbr, CLOSE_DELIMITER_FLAG),
        (rcurly, CLOSE_DELIMITER_FLAG),
    ] {
        b.set_symbol_flags(s, f);
    }
    for s in [fstart_double, fstart_single, fopen] {
        b.set_symbol_flags(s, OPEN_DELIMITER_FLAG);
    }
    for s in [fend_double, fend_single] {
        b.set_symbol_flags(s, CLOSE_DELIMITER_FLAG);
    }
    for (mode, start, text_mode, end) in [
        (LexerMode::DEFAULT, fstart_double, ftext_mode, fend_double),
        (LexerMode::DEFAULT, fstart_single, fsingle_mode, fend_single),
        (fexpr_mode, fstart_double, ftext_mode, fend_double),
        (fexpr_mode, fstart_single, fsingle_mode, fend_single),
    ] {
        b.mode_action(
            mode,
            start,
            ModeAction {
                operation: MODE_PUSH,
                target: text_mode.id(),
            },
        );
        b.mode_action(
            text_mode,
            end,
            ModeAction {
                operation: MODE_POP,
                target: 0,
            },
        );
    }
    for text_mode in [ftext_mode, fsingle_mode] {
        b.mode_action(
            text_mode,
            fopen,
            ModeAction {
                operation: MODE_PUSH,
                target: fexpr_mode.id(),
            },
        );
    }
    b.mode_action(
        fexpr_mode,
        lcurly,
        ModeAction {
            operation: asast_abi::MODE_OPEN,
            target: 0,
        },
    );
    b.mode_action(
        fexpr_mode,
        rcurly,
        ModeAction {
            operation: MODE_CLOSE,
            target: 0,
        },
    );
    let comma = punct(&mut b, ",");
    let colon = punct(&mut b, ":");
    let dot = punct(&mut b, ".");
    let assign = punct(&mut b, "=");
    let plus = punct(&mut b, "+");
    let minus = punct(&mut b, "-");
    let star = punct(&mut b, "*");
    let slash = punct(&mut b, "/");
    let percent = punct(&mut b, "%");
    let floor_div = punct(&mut b, "//");
    let power = punct(&mut b, "**");
    let bit_or = punct(&mut b, "|");
    let bit_xor = punct(&mut b, "^");
    let bit_and = punct(&mut b, "&");
    let bit_not = punct(&mut b, "~");
    let shift_left = punct(&mut b, "<<");
    let shift_right = punct(&mut b, ">>");
    let ellipsis = punct(&mut b, "...");
    let eq = punct(&mut b, "==");
    let ne = punct(&mut b, "!=");
    let lt = punct(&mut b, "<");
    let le = punct(&mut b, "<=");
    let gt = punct(&mut b, ">");
    let ge = punct(&mut b, ">=");
    let plus_eq = punct(&mut b, "+=");
    let minus_eq = punct(&mut b, "-=");
    let star_eq = punct(&mut b, "*=");
    let slash_eq = punct(&mut b, "/=");
    let arrow = punct(&mut b, "->");
    let at = punct(&mut b, "@");
    b.copy_lexer_mode(LexerMode::DEFAULT, fexpr_mode);
    b.set_token_modes(fconversion, &[fexpr_mode]);
    b.set_token_modes(fstart_double, &[LexerMode::DEFAULT, fexpr_mode]);
    b.set_token_modes(fstart_single, &[LexerMode::DEFAULT, fexpr_mode]);
    b.set_token_modes(fend_double, &[ftext_mode]);
    b.set_token_modes(fend_single, &[fsingle_mode]);
    b.set_token_modes(ftext_double, &[ftext_mode]);
    b.set_token_modes(ftext_single, &[fsingle_mode]);
    b.set_token_modes(fbrace_escape, &[ftext_mode, fsingle_mode]);
    b.set_token_modes(fopen, &[ftext_mode, fsingle_mode]);
    let document = b.nonterminal("document", true);
    let stmts = b.nonterminal("statements", false);
    let stmt = b.nonterminal("statement", false);
    let suite = b.nonterminal("suite", false);
    let simple = b.nonterminal("simple_statement", false);
    let expr = b.nonterminal("expression", true);
    let disj = b.nonterminal("or_expression", true);
    let lambda_expression = b.nonterminal("lambda_expression", true);
    let atom = b.nonterminal("atom", false);
    let formatted_string = b.nonterminal("formatted_string", true);
    let formatted_parts = b.nonterminal("formatted_string_parts", false);
    let formatted_part = b.nonterminal("formatted_string_part", true);
    let formatted_field = b.nonterminal("formatted_field", true);
    let postfix = b.nonterminal("postfix", true);
    let target = b.nonterminal("target", false);
    let dotted_name = b.nonterminal("dotted_name", false);
    let params = b.nonterminal("parameters", true);
    let keyword_only_suffix = b.nonterminal("keyword_only_parameter_suffix", false);
    let posonly_param = b.nonterminal("positional_only_parameter", false);
    let variadic_param = b.nonterminal("variadic_parameter", false);
    let positional_suffix = b.nonterminal("positional_parameter_suffix", false);
    let variadic_suffix = b.nonterminal("variadic_parameter_suffix", false);
    let post_slash_suffix = b.nonterminal("post_slash_parameter_suffix", false);
    let param = b.nonterminal("parameter", true);
    let args = b.nonterminal("arguments", true);
    let arg = b.nonterminal("argument", true);
    let items = b.nonterminal("items", false);
    let tuple_items = b.nonterminal("tuple_items", false);
    let tuple_suffix = b.nonterminal("tuple_suffix", false);
    let target_list = b.nonterminal("target_list", false);
    let comprehension = b.nonterminal("comprehension_clause", true);
    let comprehension_tail = b.nonterminal("comprehension_tail", false);
    let generator = b.nonterminal("generator_expression", true);
    let adjacent_text_strings = b.nonterminal("adjacent_text_strings", true);
    let adjacent_bytes_strings = b.nonterminal("adjacent_bytes_strings", true);
    let elifs = b.nonterminal("elif_clauses", false);
    let opt_else = b.nonterminal("else_clause", false);
    b.production(document, [stmts]);
    b.production(stmts, []);
    b.production(stmts, [stmts, stmt]);
    b.production(stmt, [simple, newline]);
    b.production(stmt, [newline]);
    let func_tail = b.nonterminal("function_tail", false);
    b.production(func_tail, [lpar, params, rpar, colon, suite]);
    b.production(func_tail, [lpar, rpar, colon, suite]);
    b.production(func_tail, [lpar, params, rpar, arrow, expr, colon, suite]);
    b.production(func_tail, [lpar, rpar, arrow, expr, colon, suite]);
    let decorator = b.nonterminal("decorator", true);
    let decorators = b.nonterminal("decorators", false);
    b.production(decorator, [at, expr, newline]);
    b.production(decorators, [decorator]);
    b.production(decorators, [decorators, decorator]);
    // Function forms use a helper to keep empty parameter lists unambiguous.
    let function = b.nonterminal("function_definition", true);
    b.production(function, [kdef, id, func_tail]);
    b.production(function, [kasync, kdef, id, func_tail]);
    b.production(function, [decorators, kdef, id, func_tail]);
    b.production(function, [decorators, kasync, kdef, id, func_tail]);
    b.production(stmt, [function]);
    let class = b.nonterminal("class_definition", true);
    b.production(class, [kclass, id, colon, suite]);
    b.production(class, [kclass, id, lpar, args, rpar, colon, suite]);
    b.production(class, [kclass, id, lpar, rpar, colon, suite]);
    b.production(class, [decorators, kclass, id, colon, suite]);
    b.production(
        class,
        [decorators, kclass, id, lpar, args, rpar, colon, suite],
    );
    b.production(class, [decorators, kclass, id, lpar, rpar, colon, suite]);
    b.production(stmt, [class]);
    let ifnode = b.nonterminal("if_statement", true);
    b.production(ifnode, [kif, expr, colon, suite, elifs, opt_else]);
    b.production(elifs, []);
    b.production(elifs, [elifs, kelif, expr, colon, suite]);
    b.production(opt_else, []);
    b.production(opt_else, [kelse, colon, suite]);
    b.production(stmt, [ifnode]);
    let whilenode = b.nonterminal("while_statement", true);
    b.production(whilenode, [kwhile, expr, colon, suite, opt_else]);
    b.production(stmt, [whilenode]);
    b.production(target_list, [target]);
    b.production(target_list, [target_list, comma, target]);
    let fornode = b.nonterminal("for_statement", true);
    b.production(
        fornode,
        [kfor, target_list, kin, expr, colon, suite, opt_else],
    );
    b.production(
        fornode,
        [kasync, kfor, target_list, kin, expr, colon, suite, opt_else],
    );
    b.production(stmt, [fornode]);
    let withnode = b.nonterminal("with_statement", true);
    let with_item = b.nonterminal("with_item", false);
    let with_items = b.nonterminal("with_items", false);
    b.production(with_item, [expr]);
    b.production(with_item, [expr, kas, target]);
    b.production(with_items, [with_item]);
    b.production(with_items, [with_items, comma, with_item]);
    b.production(withnode, [kwith, with_items, colon, suite]);
    b.production(withnode, [kasync, kwith, with_items, colon, suite]);
    b.production(stmt, [withnode]);
    let trynode = b.nonterminal("try_statement", true);
    let excepts = b.nonterminal("except_clauses", false);
    let except_clause = b.nonterminal("except_clause", true);
    let finally_clause = b.nonterminal("finally_clause", true);
    b.production(except_clause, [kexcept, expr, colon, suite]);
    b.production(except_clause, [kexcept, expr, kas, id, colon, suite]);
    b.production(excepts, [except_clause]);
    b.production(excepts, [excepts, except_clause]);
    let bare_except = b.nonterminal("bare_except", true);
    b.production(bare_except, [kexcept, colon, suite]);
    b.production(finally_clause, [kfinally, colon, suite]);
    b.production(trynode, [ktry, colon, suite, excepts, opt_else]);
    b.production(
        trynode,
        [ktry, colon, suite, excepts, bare_except, opt_else],
    );
    b.production(trynode, [ktry, colon, suite, bare_except]);
    b.production(trynode, [ktry, colon, suite, bare_except, finally_clause]);
    b.production(
        trynode,
        [ktry, colon, suite, excepts, opt_else, finally_clause],
    );
    b.production(
        trynode,
        [
            ktry,
            colon,
            suite,
            excepts,
            bare_except,
            opt_else,
            finally_clause,
        ],
    );
    b.production(trynode, [ktry, colon, suite, finally_clause]);
    b.production(stmt, [trynode]);
    b.production(suite, [newline, ind, stmts, ded]);
    b.production(suite, [kpass, newline]);
    b.production(suite, [ellipsis, newline]);
    b.production(simple, [kreturn]);
    b.production(simple, [kreturn, expr]);
    b.production(simple, [kreturn, tuple_items]);
    b.production(simple, [kyield]);
    b.production(simple, [kyield, expr]);
    b.production(simple, [kyield, kfrom, expr]);
    b.production(simple, [kpass]);
    b.production(simple, [kbreak]);
    b.production(simple, [kcontinue]);
    b.production(simple, [kraise]);
    b.production(simple, [kraise, expr]);
    b.production(simple, [kraise, expr, kfrom, expr]);
    b.production(simple, [kassert, expr]);
    b.production(simple, [kassert, expr, comma, expr]);
    let deletion = b.nonterminal("delete_statement", true);
    b.production(deletion, [kdel, target_list]);
    b.production(simple, [deletion]);
    let assignment = b.nonterminal("assignment", true);
    let annotated_target = b.nonterminal("annotated_target", false);
    b.production(assignment, [target, assign, expr]);
    b.production(assignment, [target, assign, tuple_items]);
    b.production(assignment, [annotated_target, colon, expr]);
    b.production(assignment, [annotated_target, colon, expr, assign, expr]);
    b.production(assignment, [id, comma, id, assign, expr]);
    b.production(assignment, [id, comma, id, assign, tuple_items]);
    b.production(assignment, [target, assign, target, assign, expr]);
    b.production(
        assignment,
        [target, assign, target, assign, target, assign, expr],
    );
    b.production(simple, [assignment]);
    for (op, name) in [
        (plus_eq, "add"),
        (minus_eq, "sub"),
        (star_eq, "mul"),
        (slash_eq, "div"),
    ] {
        let n = b.nonterminal(name, true);
        b.production(n, [target, op, expr]);
        b.production(simple, [n]);
    }
    let import_alias = b.nonterminal("import_alias", false);
    let import_names = b.nonterminal("import_names", false);
    b.production(import_alias, [dotted_name]);
    b.production(import_alias, [dotted_name, kas, id]);
    b.production(import_names, [import_alias]);
    b.production(import_names, [import_names, comma, import_alias]);
    b.production(simple, [kimport, import_names]);
    let relative_prefix = b.nonterminal("relative_import_prefix", false);
    let import_module = b.nonterminal("import_module", false);
    b.production(relative_prefix, [dot]);
    b.production(relative_prefix, [ellipsis]);
    b.production(relative_prefix, [relative_prefix, dot]);
    b.production(relative_prefix, [relative_prefix, ellipsis]);
    b.production(import_module, [dotted_name]);
    b.production(import_module, [relative_prefix]);
    b.production(import_module, [relative_prefix, dotted_name]);
    b.production(simple, [kfrom, import_module, kimport, import_names]);
    b.production(
        simple,
        [kfrom, import_module, kimport, lpar, import_names, rpar],
    );
    b.production(
        simple,
        [
            kfrom,
            import_module,
            kimport,
            lpar,
            import_names,
            comma,
            rpar,
        ],
    );
    b.production(simple, [kfrom, import_module, kimport, star]);
    b.production(simple, [expr]);
    b.production(target, [id]);
    b.production(annotated_target, [id]);
    b.production(dotted_name, [id]);
    b.production(dotted_name, [dotted_name, dot, id]);
    b.production(target, [postfix, dot, id]);
    b.production(annotated_target, [postfix, dot, id]);
    b.production(target, [postfix, lbr, expr, rbr]);
    b.production(annotated_target, [postfix, lbr, expr, rbr]);
    b.production(target, [postfix, lbr, expr, colon, expr, rbr]);
    b.production(target, [postfix, lbr, colon, expr, rbr]);
    b.production(target, [postfix, lbr, expr, colon, rbr]);
    b.production(annotated_target, [postfix, lbr, expr, colon, expr, rbr]);
    b.production(annotated_target, [postfix, lbr, colon, expr, rbr]);
    b.production(annotated_target, [postfix, lbr, expr, colon, rbr]);
    b.production(params, [posonly_param, positional_suffix]);
    b.production(params, [variadic_param, variadic_suffix]);
    b.production(params, [star, comma, param, keyword_only_suffix]);
    b.production(keyword_only_suffix, []);
    b.production(keyword_only_suffix, [comma]);
    b.production(keyword_only_suffix, [comma, param, keyword_only_suffix]);
    b.production(positional_suffix, []);
    b.production(positional_suffix, [comma]);
    b.production(positional_suffix, [comma, posonly_param, positional_suffix]);
    b.production(positional_suffix, [comma, slash, post_slash_suffix]);
    b.production(positional_suffix, [comma, variadic_param, variadic_suffix]);
    b.production(
        positional_suffix,
        [comma, star, comma, param, keyword_only_suffix],
    );
    b.production(post_slash_suffix, [comma, variadic_param, variadic_suffix]);
    b.production(
        post_slash_suffix,
        [comma, star, comma, param, keyword_only_suffix],
    );
    b.production(variadic_suffix, []);
    b.production(variadic_suffix, [comma]);
    b.production(variadic_suffix, [comma, param, variadic_suffix]);
    b.production(variadic_suffix, [comma, power, id]);
    b.production(variadic_suffix, [comma, power, id, colon, expr]);
    b.production(variadic_suffix, [comma, power, id, comma]);
    b.production(variadic_suffix, [comma, power, id, colon, expr, comma]);
    b.production(post_slash_suffix, []);
    b.production(post_slash_suffix, [comma]);
    b.production(post_slash_suffix, [comma, param, post_slash_suffix]);
    b.production(posonly_param, [id]);
    b.production(posonly_param, [id, colon, expr]);
    b.production(posonly_param, [id, assign, expr]);
    b.production(posonly_param, [id, colon, expr, assign, expr]);
    b.production(variadic_param, [star, id]);
    b.production(variadic_param, [star, id, colon, expr]);
    b.production(variadic_param, [power, id]);
    b.production(variadic_param, [power, id, colon, expr]);
    b.production(param, [id]);
    b.production(param, [id, colon, expr]);
    b.production(param, [id, assign, expr]);
    b.production(param, [id, colon, expr, assign, expr]);
    b.production(args, [arg]);
    b.production(args, [arg, comma]);
    b.production(args, [arg, comma, args]);
    b.production(arg, [expr]);
    b.production(arg, [id, assign, expr]);
    b.production(arg, [star, expr]);
    b.production(arg, [power, expr]);
    b.production(items, [expr]);
    b.production(items, [items, comma, expr]);
    b.production(tuple_items, [expr, comma]);
    b.production(tuple_items, [expr, comma, expr, tuple_suffix]);
    b.production(tuple_suffix, []);
    b.production(tuple_suffix, [comma]);
    b.production(tuple_suffix, [comma, expr, tuple_suffix]);
    let dict_items = b.nonterminal("dict_items", false);
    let dict_entry = b.nonterminal("dict_entry", true);
    b.production(dict_entry, [disj, colon, expr]);
    b.production(dict_entry, [power, expr]);
    b.production(dict_items, [dict_entry]);
    b.production(dict_items, [dict_items, comma, dict_entry]);
    let set_items = b.nonterminal("set_items", false);
    b.production(set_items, [expr]);
    b.production(set_items, [set_items, comma, expr]);
    let conj = b.nonterminal("and_expression", true);
    let bit_or_expr = b.nonterminal("bitwise_or", true);
    let bit_xor_expr = b.nonterminal("bitwise_xor", true);
    let bit_and_expr = b.nonterminal("bitwise_and", true);
    let shift_expr = b.nonterminal("shift", true);
    let negation = b.nonterminal("not_expression", true);
    let compare = b.nonterminal("comparison", true);
    let sum = b.nonterminal("sum", true);
    let product = b.nonterminal("product", true);
    let unary = b.nonterminal("unary", true);
    b.production(expr, [disj]);
    b.production(expr, [lambda_expression]);
    b.production(expr, [disj, kif, disj, kelse, expr]);
    b.production(lambda_expression, [klambda, id, colon, expr]);
    b.production(lambda_expression, [klambda, colon, expr]);
    b.production(disj, [conj]);
    b.production(disj, [disj, kor, conj]);
    b.production(conj, [negation]);
    b.production(conj, [conj, kand, negation]);
    b.production(negation, [knot, negation]);
    b.production(negation, [compare]);
    b.production(compare, [bit_or_expr]);
    for op in [eq, ne, lt, le, gt, ge, kin, kis] {
        b.production(compare, [compare, op, bit_or_expr]);
    }
    b.production(compare, [compare, kis, knot, bit_or_expr]);
    b.production(compare, [compare, knot, kin, bit_or_expr]);
    b.production(sum, [product]);
    b.production(sum, [sum, plus, product]);
    b.production(sum, [sum, minus, product]);
    b.production(product, [unary]);
    for op in [star, slash, percent, at] {
        b.production(product, [product, op, unary]);
    }
    b.production(product, [product, floor_div, unary]);
    b.production(shift_expr, [sum]);
    b.production(shift_expr, [shift_expr, shift_left, sum]);
    b.production(shift_expr, [shift_expr, shift_right, sum]);
    b.production(bit_and_expr, [shift_expr]);
    b.production(bit_and_expr, [bit_and_expr, bit_and, shift_expr]);
    b.production(bit_xor_expr, [bit_and_expr]);
    b.production(bit_xor_expr, [bit_xor_expr, bit_xor, bit_and_expr]);
    b.production(bit_or_expr, [bit_xor_expr]);
    b.production(bit_or_expr, [bit_or_expr, bit_or, bit_xor_expr]);
    b.production(unary, [postfix, power, unary]);
    b.production(unary, [minus, unary]);
    b.production(unary, [plus, unary]);
    b.production(unary, [bit_not, unary]);
    b.production(unary, [kawait, unary]);
    b.production(unary, [postfix]);
    b.production(postfix, [atom]);
    b.production(postfix, [postfix, lpar, args, rpar]);
    b.production(postfix, [postfix, lpar, generator, rpar]);
    b.production(postfix, [postfix, lpar, rpar]);
    b.production(postfix, [postfix, dot, id]);
    b.production(postfix, [postfix, lbr, expr, rbr]);
    b.production(postfix, [postfix, lbr, tuple_items, rbr]);
    b.production(postfix, [postfix, lbr, expr, colon, expr, rbr]);
    b.production(postfix, [postfix, lbr, expr, colon, expr, colon, expr, rbr]);
    b.production(postfix, [postfix, lbr, colon, expr, rbr]);
    b.production(postfix, [postfix, lbr, colon, expr, colon, expr, rbr]);
    b.production(postfix, [postfix, lbr, expr, colon, rbr]);
    b.production(postfix, [postfix, lbr, expr, colon, colon, expr, rbr]);
    b.production(postfix, [postfix, lbr, colon, colon, expr, rbr]);
    b.production(atom, [id]);
    b.production(atom, [number]);
    b.production(atom, [string]);
    b.production(atom, [bytes_string]);
    b.production(atom, [adjacent_text_strings]);
    b.production(atom, [adjacent_bytes_strings]);
    for first in [string, formatted_string] {
        for second in [string, formatted_string] {
            b.production(adjacent_text_strings, [first, second]);
        }
    }
    b.production(adjacent_text_strings, [adjacent_text_strings, string]);
    b.production(
        adjacent_text_strings,
        [adjacent_text_strings, formatted_string],
    );
    b.production(adjacent_bytes_strings, [bytes_string, bytes_string]);
    b.production(
        adjacent_bytes_strings,
        [adjacent_bytes_strings, bytes_string],
    );
    b.production(atom, [formatted_string]);
    b.production(
        formatted_string,
        [fstart_double, formatted_parts, fend_double],
    );
    b.production(
        formatted_string,
        [fstart_single, formatted_parts, fend_single],
    );
    b.production(formatted_parts, []);
    b.production(formatted_parts, [formatted_parts, formatted_part]);
    b.production(formatted_part, [ftext_double]);
    b.production(formatted_part, [ftext_single]);
    b.production(formatted_part, [fbrace_escape]);
    b.production(formatted_part, [formatted_field]);
    b.production(formatted_field, [fopen, expr, rcurly]);
    b.production(formatted_field, [fopen, expr, fconversion, rcurly]);
    b.production(atom, [ktrue]);
    b.production(atom, [kfalse]);
    b.production(atom, [knone]);
    b.production(atom, [ellipsis]);
    b.production(atom, [lpar, rpar]);
    b.production(atom, [lpar, expr, rpar]);
    b.production(atom, [lpar, tuple_items, rpar]);
    b.production(atom, [lpar, generator, rpar]);
    b.production(generator, [expr, comprehension]);
    b.production(
        comprehension,
        [kfor, target_list, kin, disj, comprehension_tail],
    );
    b.production(comprehension_tail, []);
    b.production(comprehension_tail, [kif, disj, comprehension_tail]);
    b.production(comprehension_tail, [comprehension]);
    b.production(atom, [lbr, rbr]);
    b.production(atom, [lbr, items, rbr]);
    b.production(atom, [lbr, items, comma, rbr]);
    b.production(atom, [lbr, expr, comprehension, rbr]);
    b.production(atom, [lcurly, rcurly]);
    b.production(atom, [lcurly, dict_items, rcurly]);
    b.production(atom, [lcurly, dict_items, comma, rcurly]);
    b.production(atom, [lcurly, set_items, rcurly]);
    b.production(atom, [lcurly, set_items, comma, rcurly]);
    b.production(atom, [lcurly, expr, comprehension, rcurly]);
    b.production(atom, [lcurly, disj, colon, expr, comprehension, rcurly]);
    b.start(document);
    b.compile()
        .expect("built-in Python subset grammar must compile")
}

fn ident() -> Regex {
    Regex::sequence([
        Regex::choice([
            Regex::range(b'a', b'z'),
            Regex::range(b'A', b'Z'),
            Regex::byte(b'_'),
        ]),
        Regex::choice([
            Regex::range(b'a', b'z'),
            Regex::range(b'A', b'Z'),
            Regex::range(b'0', b'9'),
            Regex::byte(b'_'),
        ])
        .zero_or_more(),
    ])
}
fn number_pattern() -> Regex {
    let separated = |digit: Regex| {
        Regex::sequence([
            digit.clone(),
            Regex::sequence([Regex::byte(b'_').optional(), digit]).zero_or_more(),
        ])
    };
    let digit = Regex::range(b'0', b'9');
    let digits = separated(digit.clone());
    let integer = Regex::choice([
        Regex::sequence([
            Regex::range(b'1', b'9'),
            Regex::sequence([Regex::byte(b'_').optional(), digit]).zero_or_more(),
        ]),
        Regex::sequence([
            Regex::byte(b'0'),
            Regex::sequence([Regex::byte(b'_').optional(), Regex::byte(b'0')]).zero_or_more(),
        ]),
    ]);
    let exponent = Regex::sequence([
        Regex::choice([Regex::byte(b'e'), Regex::byte(b'E')]),
        Regex::choice([Regex::byte(b'+'), Regex::byte(b'-')]).optional(),
        digits.clone(),
    ]);
    let fraction = Regex::choice([
        Regex::sequence([digits.clone(), Regex::byte(b'.'), digits.clone().optional()]),
        Regex::sequence([Regex::byte(b'.'), digits.clone()]),
    ]);
    let decimal = Regex::choice([
        Regex::sequence([fraction, exponent.clone().optional()]),
        Regex::sequence([digits, exponent]),
    ]);
    let hex = Regex::sequence([
        Regex::byte(b'0'),
        Regex::choice([Regex::byte(b'x'), Regex::byte(b'X')]),
        Regex::byte(b'_').optional(),
        separated(Regex::choice([
            Regex::range(b'0', b'9'),
            Regex::range(b'a', b'f'),
            Regex::range(b'A', b'F'),
        ])),
    ]);
    let octal = Regex::sequence([
        Regex::byte(b'0'),
        Regex::choice([Regex::byte(b'o'), Regex::byte(b'O')]),
        Regex::byte(b'_').optional(),
        separated(Regex::range(b'0', b'7')),
    ]);
    let binary = Regex::sequence([
        Regex::byte(b'0'),
        Regex::choice([Regex::byte(b'b'), Regex::byte(b'B')]),
        Regex::byte(b'_').optional(),
        separated(Regex::choice([Regex::byte(b'0'), Regex::byte(b'1')])),
    ]);
    Regex::choice([hex, octal, binary, decimal, integer])
}
fn quoted_string_pattern(raw: bool) -> Regex {
    let hex_digit = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let esc = if raw {
        Regex::sequence([Regex::byte(b'\\'), Regex::range(1, 255)])
    } else {
        Regex::sequence([
            Regex::byte(b'\\'),
            Regex::choice([
                Regex::bytes(b"\\'\"nrt0abfv"),
                Regex::sequence([Regex::byte(b'x'), hex_digit.clone(), hex_digit]),
            ]),
        ])
    };
    let single = Regex::sequence([
        Regex::byte(b'\''),
        Regex::choice([
            Regex::range(0x20, 0x26),
            Regex::range(0x28, 0x5b),
            Regex::range(0x5d, 0xff),
            esc.clone(),
        ])
        .zero_or_more(),
        Regex::byte(b'\''),
    ]);
    let double = Regex::sequence([
        Regex::byte(b'\"'),
        Regex::choice([
            Regex::range(0x20, 0x21),
            Regex::range(0x23, 0x5b),
            Regex::range(0x5d, 0xff),
            esc,
        ])
        .zero_or_more(),
        Regex::byte(b'"'),
    ]);
    let triple_single = triple_string(b'\'', b"'''", b"'''");
    let triple_double = triple_string(b'"', b"\"\"\"", b"\"\"\"");
    Regex::choice([triple_single, triple_double, single, double])
}

fn string_pattern() -> Regex {
    let quoted = quoted_string_pattern(false);
    Regex::choice([
        quoted.clone(),
        Regex::sequence([
            Regex::choice([Regex::byte(b'r'), Regex::byte(b'R')]),
            quoted_string_pattern(true),
        ]),
        Regex::sequence([
            Regex::choice([Regex::byte(b'u'), Regex::byte(b'U')]),
            quoted,
        ]),
    ])
}

fn bytes_string_pattern() -> Regex {
    let bytes = Regex::choice([Regex::byte(b'b'), Regex::byte(b'B')]);
    let raw = Regex::choice([Regex::byte(b'r'), Regex::byte(b'R')]);
    Regex::choice([
        Regex::sequence([bytes.clone(), quoted_string_pattern(false)]),
        Regex::sequence([
            Regex::choice([
                Regex::sequence([bytes.clone(), raw.clone()]),
                Regex::sequence([raw, bytes]),
            ]),
            quoted_string_pattern(true),
        ]),
    ])
}

fn fstring_text(quote: u8) -> Regex {
    let safe = if quote == b'\"' {
        Regex::Bytes(vec![
            (0, 9),
            (11, 12),
            (14, 33),
            (35, 91),
            (93, 122),
            (124, 124),
            (126, 255),
        ])
    } else {
        Regex::Bytes(vec![
            (0, 9),
            (11, 12),
            (14, 38),
            (40, 91),
            (93, 122),
            (124, 124),
            (126, 255),
        ])
    };
    let escaped = Regex::sequence([Regex::byte(b'\\'), Regex::Bytes(vec![(0, 255)])]);
    Regex::choice([safe, escaped]).one_or_more()
}

fn triple_string(quote: u8, open: &[u8], close: &[u8]) -> Regex {
    let body = Regex::choice([
        Regex::choice([
            Regex::range(0, quote.saturating_sub(1)),
            Regex::range(quote.saturating_add(1), 255),
        ]),
        Regex::sequence([Regex::byte(quote), Regex::byte(quote)]),
    ])
    .zero_or_more();
    Regex::sequence([
        Regex::literal(std::str::from_utf8(open).unwrap()),
        body,
        Regex::literal(std::str::from_utf8(close).unwrap()),
    ])
}

#[cfg(test)]
mod tests;
