//! A deterministic LR(1) Go grammar for the table-driven AArch64 assembly parser.

use std::{collections::BTreeMap, sync::OnceLock};

use ironoak_abi::{Grammar, MODE_SWITCH, ModeAction, ModeGrammar};
use ironoak_grammar::{GrammarBuilder, Limits, OwnedGrammar, Regex};
use regex_syntax::{
    hir::{Class, HirKind},
    utf8::Utf8Sequences,
};

/// Returns immutable tables that remain valid for the life of the process.
pub fn grammar() -> &'static Grammar {
    &mode_grammar().common
}

/// Returns immutable mode-aware tables that remain valid for the life of the process.
pub fn mode_grammar() -> &'static ModeGrammar {
    tables().as_mode_abi().expect("Go grammar uses lexer modes")
}

/// Returns the owned Go grammar tables for host dispatch.
pub fn tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(build)
}

fn build() -> OwnedGrammar {
    let mut g = GrammarBuilder::new();
    g.merge_compatible_states(true);
    g.limits(Limits {
        max_nfa_states: 65_536,
        max_dfa_states: 16_384,
        max_lr_items: 8_000_000,
        max_lr_states: 16_384,
        ..Limits::default()
    });
    let token = |g: &mut GrammarBuilder, name: &str, regex: Regex| g.terminal(name, regex, false);
    g.skip("whitespace", Regex::bytes(b" \t\r").one_or_more());
    let newline_skip = g.skip("newline_trivia", Regex::byte(b'\n'));
    g.skip(
        "line_comment",
        Regex::sequence([Regex::literal("//"), not_bytes(b"\r\n").zero_or_more()]),
    );
    let comment_star = Regex::byte(b'*');
    let comment_line = Regex::choice([
        not_bytes(b"*\n"),
        Regex::sequence([comment_star.clone().one_or_more(), not_bytes(b"*/\n")]),
    ])
    .zero_or_more();
    let comment_body = Regex::choice([
        not_bytes(b"*"),
        Regex::sequence([comment_star.clone().one_or_more(), not_bytes(b"*/")]),
    ])
    .zero_or_more();
    g.skip(
        "block_comment",
        Regex::sequence([
            Regex::literal("/*"),
            comment_line.clone(),
            comment_star.clone().one_or_more(),
            Regex::byte(b'/'),
        ]),
    );
    let multiline_comment = Regex::sequence([
        Regex::literal("/*"),
        comment_line,
        comment_star.clone().zero_or_more(),
        Regex::byte(b'\n'),
        comment_body,
        comment_star.one_or_more(),
        Regex::byte(b'/'),
    ]);
    let multiline_skip = g.skip("multiline_comment_trivia", multiline_comment.clone());

    let kpackage = token(&mut g, "package", Regex::literal("package"));
    let kimport = token(&mut g, "import", Regex::literal("import"));
    let kfunc = token(&mut g, "func", Regex::literal("func"));
    let ktype = token(&mut g, "type_keyword", Regex::literal("type"));
    let kstruct = token(&mut g, "struct", Regex::literal("struct"));
    let kinterface = token(&mut g, "interface", Regex::literal("interface"));
    let ktilde = token(&mut g, "~", Regex::literal("~"));
    let kmap = token(&mut g, "map", Regex::literal("map"));
    let kchan = token(&mut g, "chan", Regex::literal("chan"));
    let kvar = token(&mut g, "var", Regex::literal("var"));
    let kconst = token(&mut g, "const", Regex::literal("const"));
    let kselect = token(&mut g, "select", Regex::literal("select"));
    let kreturn = token(&mut g, "return", Regex::literal("return"));
    let kif = token(&mut g, "if", Regex::literal("if"));
    let kelse = token(&mut g, "else", Regex::literal("else"));
    let kfor = token(&mut g, "for", Regex::literal("for"));
    let krange = token(&mut g, "range", Regex::literal("range"));
    let kswitch = token(&mut g, "switch", Regex::literal("switch"));
    let kcase = token(&mut g, "case", Regex::literal("case"));
    let kdefault = token(&mut g, "default", Regex::literal("default"));
    let kdefer = token(&mut g, "defer", Regex::literal("defer"));
    let kgo = token(&mut g, "go", Regex::literal("go"));
    let kbreak = token(&mut g, "break", Regex::literal("break"));
    let kcontinue = token(&mut g, "continue", Regex::literal("continue"));
    let kgoto = token(&mut g, "goto", Regex::literal("goto"));
    let kfallthrough = token(&mut g, "fallthrough", Regex::literal("fallthrough"));

    let walrus = token(&mut g, ":=", Regex::literal(":="));
    let chan_arrow = token(&mut g, "<-", Regex::literal("<-"));
    let ellipsis = token(&mut g, "...", Regex::literal("..."));
    let inc = token(&mut g, "++", Regex::literal("++"));
    let dec = token(&mut g, "--", Regex::literal("--"));
    let plus_assign = token(&mut g, "+=", Regex::literal("+="));
    let minus_assign = token(&mut g, "-=", Regex::literal("-="));
    let star_assign = token(&mut g, "*=", Regex::literal("*="));
    let slash_assign = token(&mut g, "/=", Regex::literal("/="));
    let percent_assign = token(&mut g, "%=", Regex::literal("%="));
    let and_assign = token(&mut g, "&=", Regex::literal("&="));
    let or_assign = token(&mut g, "|=", Regex::literal("|="));
    let xor_assign = token(&mut g, "^=", Regex::literal("^="));
    let shl_assign = token(&mut g, "<<=", Regex::literal("<<="));
    let shr_assign = token(&mut g, ">>=", Regex::literal(">>="));
    let and_not_assign = token(&mut g, "&^=", Regex::literal("&^="));
    let eq = token(&mut g, "==", Regex::literal("=="));
    let neq = token(&mut g, "!=", Regex::literal("!="));
    let lte = token(&mut g, "<=", Regex::literal("<="));
    let gte = token(&mut g, ">=", Regex::literal(">="));
    let shl = token(&mut g, "<<", Regex::literal("<<"));
    let shr = token(&mut g, ">>", Regex::literal(">>"));
    let and_not = token(&mut g, "&^", Regex::literal("&^"));
    let and = token(&mut g, "&&", Regex::literal("&&"));
    let or = token(&mut g, "||", Regex::literal("||"));
    let assign = token(&mut g, "=", Regex::literal("="));
    let colon = token(&mut g, ":", Regex::literal(":"));
    let explicit_semi = token(&mut g, ";", Regex::literal(";"));
    let comma = token(&mut g, ",", Regex::literal(","));
    let dot = token(&mut g, ".", Regex::literal("."));
    let lp = token(&mut g, "(", Regex::literal("("));
    let rp = token(&mut g, ")", Regex::literal(")"));
    let lb = token(&mut g, "{", Regex::literal("{"));
    let rb = token(&mut g, "}", Regex::literal("}"));
    let ls = token(&mut g, "[", Regex::literal("["));
    let rs = token(&mut g, "]", Regex::literal("]"));
    let plus = token(&mut g, "+", Regex::literal("+"));
    let minus = token(&mut g, "-", Regex::literal("-"));
    let star = token(&mut g, "*", Regex::literal("*"));
    let slash = token(&mut g, "/", Regex::literal("/"));
    let percent = token(&mut g, "%", Regex::literal("%"));
    let amp = token(&mut g, "&", Regex::literal("&"));
    let pipe = token(&mut g, "|", Regex::literal("|"));
    let caret = token(&mut g, "^", Regex::literal("^"));
    let lt = token(&mut g, "<", Regex::literal("<"));
    let gt = token(&mut g, ">", Regex::literal(">"));
    let not = token(&mut g, "!", Regex::literal("!"));

    let id = g.terminal("identifier", identifier_pattern(), true);
    let number = g.terminal("number", number_pattern(), true);
    let string = g.terminal("string", string_pattern(), true);
    let rune = g.terminal("rune", rune_pattern(), true);

    let newline_semi = token(
        &mut g,
        "newline_semicolon",
        Regex::choice([Regex::byte(b'\n'), multiline_comment]),
    );
    let after_end = g.lexer_mode("after_statement_ending_token");
    g.copy_lexer_mode(ironoak_grammar::LexerMode::DEFAULT, after_end);
    g.set_token_modes(newline_skip, &[ironoak_grammar::LexerMode::DEFAULT]);
    g.set_token_modes(multiline_skip, &[ironoak_grammar::LexerMode::DEFAULT]);
    g.set_token_modes(newline_semi, &[after_end]);

    let ending_tokens = [
        id,
        number,
        string,
        rune,
        kbreak,
        kcontinue,
        kfallthrough,
        kreturn,
        inc,
        dec,
        rp,
        rs,
        rb,
    ];
    let tokens = [
        kpackage,
        kimport,
        kfunc,
        ktype,
        kstruct,
        kinterface,
        ktilde,
        kmap,
        kchan,
        kvar,
        kconst,
        kselect,
        kreturn,
        kif,
        kelse,
        kfor,
        krange,
        kswitch,
        kcase,
        kdefault,
        kdefer,
        kgo,
        kbreak,
        kcontinue,
        kgoto,
        kfallthrough,
        walrus,
        chan_arrow,
        ellipsis,
        inc,
        dec,
        plus_assign,
        minus_assign,
        star_assign,
        slash_assign,
        percent_assign,
        and_assign,
        or_assign,
        xor_assign,
        shl_assign,
        shr_assign,
        and_not_assign,
        eq,
        neq,
        lte,
        gte,
        shl,
        shr,
        and_not,
        and,
        or,
        assign,
        colon,
        explicit_semi,
        comma,
        dot,
        lp,
        rp,
        lb,
        rb,
        ls,
        rs,
        plus,
        minus,
        star,
        slash,
        percent,
        amp,
        pipe,
        caret,
        lt,
        gt,
        not,
        id,
        number,
        string,
        rune,
    ];
    for terminal in tokens {
        g.set_token_modes(terminal, &[ironoak_grammar::LexerMode::DEFAULT, after_end]);
        g.mode_action(
            after_end,
            terminal,
            ModeAction {
                operation: MODE_SWITCH,
                target: if ending_tokens.contains(&terminal) {
                    after_end.id()
                } else {
                    0
                },
            },
        );
    }
    for terminal in ending_tokens {
        g.mode_action(
            ironoak_grammar::LexerMode::DEFAULT,
            terminal,
            ModeAction {
                operation: MODE_SWITCH,
                target: after_end.id(),
            },
        );
    }
    g.mode_action(
        after_end,
        newline_semi,
        ModeAction {
            operation: MODE_SWITCH,
            target: 0,
        },
    );

    let source_file = g.nonterminal("source_file", true);
    let pkg_clause = g.nonterminal("package_clause", true);
    let top_items = g.nonterminal("top_level_items", false);
    let snippet_items = g.nonterminal("snippet_items", false);
    let import_decl = g.nonterminal("import_declaration", true);
    let import_specs = g.nonterminal("import_specs", false);
    let import_spec = g.nonterminal("import_spec", true);
    let func_decl = g.nonterminal("function_declaration", true);
    let method_decl = g.nonterminal("method_declaration", true);
    let receiver = g.nonterminal("receiver", true);
    let params = g.nonterminal("parameter_list", true);
    let param_items = g.nonterminal("parameter_items", false);
    let param = g.nonterminal("parameter_declaration", true);
    let opt_return = g.nonterminal("optional_return_type", false);
    let return_types = g.nonterminal("return_type_list", false);
    let type_decl = g.nonterminal("type_declaration", true);
    let type_specs = g.nonterminal("type_specs", false);
    let type_spec = g.nonterminal("type_spec", false);
    let struct_type = g.nonterminal("struct_type", true);
    let field_decls = g.nonterminal("field_declarations", false);
    let field_decl = g.nonterminal("field_declaration", true);
    let interface_type = g.nonterminal("interface_type", true);
    let method_specs = g.nonterminal("method_specs", false);
    let method_spec = g.nonterminal("method_spec", true);
    let var_decl = g.nonterminal("var_declaration", true);
    let const_decl = g.nonterminal("const_declaration", true);
    let var_specs = g.nonterminal("variable_specs", false);
    let var_spec = g.nonterminal("variable_spec", false);
    let const_specs = g.nonterminal("constant_specs", false);
    let const_spec = g.nonterminal("constant_spec", false);
    let type_params = g.nonterminal("type_parameters", true);
    let type_param_list = g.nonterminal("type_parameter_list", false);
    let type_param = g.nonterminal("type_parameter", true);
    let func_type_params = g.nonterminal("function_type_parameters", true);
    let func_type_param_list = g.nonterminal("func_type_parameter_list", false);
    let func_type_param = g.nonterminal("func_type_parameter", true);
    let constraint = g.nonterminal("type_constraint", true);
    let constraint_head = g.nonterminal("type_constraint_head", false);
    let func_extra_constraint = g.nonterminal("func_extra_constraint", false);
    let type_elem = g.nonterminal("type_elem", false);
    let type_term = g.nonterminal("type_term", false);
    let type_arg_list = g.nonterminal("type_argument_list", false);
    let ty = g.nonterminal("type", true);
    let ty_bf = g.nonterminal("bare_func_ending_type", false);
    let non_paren_ty = g.nonterminal("non_paren_type", false);
    let ty_c = g.nonterminal("complete_type", false);
    let ty_no_bracket = g.nonterminal("non_bracket_type", false);
    let unnamed_param_ty = g.nonterminal("unnamed_param_type", false);
    let qualified_type = g.nonterminal("qualified_type", true);
    let generic_type = g.nonterminal("generic_type", true);
    let qualified_generic_type = g.nonterminal("qualified_generic_type", false);
    let pointer_type = g.nonterminal("pointer_type", true);
    let pointer_type_bf = g.nonterminal("pointer_type_bf", false);
    let slice_type = g.nonterminal("slice_type", true);
    let slice_type_bf = g.nonterminal("slice_type_bf", false);
    let array_type = g.nonterminal("array_type", true);
    let array_type_bf = g.nonterminal("array_type_bf", false);
    let map_type = g.nonterminal("map_type", true);
    let map_type_bf = g.nonterminal("map_type_bf", false);
    let chan_type = g.nonterminal("channel_type", true);
    let chan_type_bf = g.nonterminal("channel_type_bf", false);
    let send_bi_chan = g.nonterminal("send_or_bi_channel_type", false);
    let send_bi_chan_bf = g.nonterminal("send_or_bi_channel_type_bf", false);
    let recv_chan = g.nonterminal("recv_channel_type", false);
    let recv_chan_bf = g.nonterminal("recv_channel_type_bf", false);
    let chan_non_recv = g.nonterminal("channel_non_recv_type", false);
    let func_type = g.nonterminal("function_type", true);
    let func_type_bf = g.nonterminal("function_type_bf", false);
    let non_expr_ty = g.nonterminal("non_expr_type", false);

    let block = g.nonterminal("block", true);
    let stmts = g.nonterminal("statements", false);
    let stmts_open = g.nonterminal("statements_open", false);
    let stmts_sep = g.nonterminal("statements_sep", false);
    let stmt = g.nonterminal("statement", false);
    let short_var_decl = g.nonterminal("short_var_declaration", true);
    let cond_short_var_decl = g.nonterminal("condition_short_var_declaration", true);
    let cond_assign_stmt = g.nonterminal("condition_assignment_statement", true);
    let cond_inc_dec_stmt = g.nonterminal("condition_inc_dec_statement", true);
    let cond_send_stmt = g.nonterminal("condition_send_statement", true);
    let cond_simple_stmt = g.nonterminal("condition_simple_statement", false);
    let opt_cond_simple_stmt = g.nonterminal("optional_condition_simple_statement", false);
    let opt_cond_expr = g.nonterminal("optional_condition_expression", false);
    let cond_expr_list = g.nonterminal("condition_expression_list", false);
    let unary_list = g.nonterminal("unary_list", false);
    let cond_unary_list = g.nonterminal("condition_unary_list", false);
    let id_list = g.nonterminal("identifier_list", false);
    let expr_list = g.nonterminal("expression_list", false);
    let assign_stmt = g.nonterminal("assignment_statement", true);
    let inc_dec_stmt = g.nonterminal("inc_dec_statement", true);
    let send_stmt = g.nonterminal("send_statement", true);
    let return_stmt = g.nonterminal("return_statement", true);
    let if_stmt = g.nonterminal("if_statement", true);
    let for_stmt = g.nonterminal("for_statement", true);
    let switch_stmt = g.nonterminal("switch_statement", true);
    let type_switch_guard = g.nonterminal("type_switch_guard", true);
    let select_stmt = g.nonterminal("select_statement", true);
    let comm_clauses = g.nonterminal("communication_clauses", false);
    let comm_clause = g.nonterminal("communication_clause", true);
    let case_clauses = g.nonterminal("case_clauses", false);
    let case_clause = g.nonterminal("case_clause", true);
    let type_switch_clauses = g.nonterminal("type_switch_clauses", false);
    let type_switch_clause = g.nonterminal("type_switch_clause", true);
    let type_case_list = g.nonterminal("type_case_list", false);
    let defer_stmt = g.nonterminal("defer_statement", true);
    let go_stmt = g.nonterminal("go_statement", true);
    let break_stmt = g.nonterminal("break_statement", true);
    let continue_stmt = g.nonterminal("continue_statement", true);
    let goto_stmt = g.nonterminal("goto_statement", true);
    let fallthrough_stmt = g.nonterminal("fallthrough_statement", true);
    let labeled_stmt = g.nonterminal("labeled_statement", true);
    let expr_stmt = g.nonterminal("expression_statement", true);

    let expr = g.nonterminal("expression", true);
    let logical_and = g.nonterminal("logical_and_expression", true);
    let comparison = g.nonterminal("comparison_expression", true);
    let additive = g.nonterminal("additive_expression", true);
    let multiplicative = g.nonterminal("multiplicative_expression", true);
    let unary = g.nonterminal("unary_expression", true);
    let postfix = g.nonterminal("postfix_expression", true);
    let call_expr = g.nonterminal("call_expression", true);
    let selector_expr = g.nonterminal("selector_expression", true);
    let index_expr = g.nonterminal("index_expression", true);
    let index_list_expr = g.nonterminal("index_list_expression", true);
    let slice_expr = g.nonterminal("slice_expression", true);
    let type_assertion = g.nonterminal("type_assertion", true);
    let conversion_expr = g.nonterminal("type_conversion_expression", true);
    let args = g.nonterminal("argument_list", true);
    let arg_items = g.nonterminal("argument_items", false);
    let composite_lit = g.nonterminal("composite_literal", true);
    let named_composite_lit = g.nonterminal("named_composite_literal", true);
    let lit_value = g.nonterminal("literal_value", false);
    let lit_elems = g.nonterminal("literal_elements", false);
    let lit_elem = g.nonterminal("literal_element", true);
    let func_lit = g.nonterminal("function_literal", true);

    let cond_expr = g.nonterminal("condition_expression", true);
    let cond_and = g.nonterminal("condition_and_expression", true);
    let cond_comparison = g.nonterminal("condition_comparison_expression", true);
    let cond_additive = g.nonterminal("condition_additive_expression", true);
    let cond_multiplicative = g.nonterminal("condition_multiplicative_expression", true);
    let cond_unary = g.nonterminal("condition_unary_expression", true);
    let cond_postfix = g.nonterminal("condition_postfix_expression", false);

    let semis = [explicit_semi, newline_semi];

    g.production(source_file, [pkg_clause, top_items]);
    g.production(source_file, [snippet_items]);
    for s in semis {
        g.production(pkg_clause, [kpackage, id, s]);
    }

    g.production(top_items, []);
    for s in semis {
        g.production(top_items, [top_items, s]);
    }
    for item in [
        import_decl,
        func_decl,
        method_decl,
        type_decl,
        var_decl,
        const_decl,
    ] {
        g.production(top_items, [item]);
        for s in semis {
            g.production(top_items, [top_items, s, item]);
        }
    }

    g.production(snippet_items, []);
    for s in semis {
        g.production(snippet_items, [snippet_items, s]);
    }
    for item in [
        import_decl,
        func_decl,
        type_decl,
        var_decl,
        const_decl,
        short_var_decl,
        assign_stmt,
        expr_stmt,
    ] {
        g.production(snippet_items, [item]);
        for s in semis {
            g.production(snippet_items, [snippet_items, s, item]);
        }
    }

    g.production(import_decl, [kimport, import_spec]);
    g.production(import_decl, [kimport, lp, import_specs, rp]);
    g.production(import_specs, []);
    g.production(import_specs, [import_specs, import_spec]);
    for s in semis {
        g.production(import_specs, [import_specs, import_spec, s]);
    }
    g.production(import_spec, [string]);
    g.production(import_spec, [id, string]);
    g.production(import_spec, [dot, string]);

    g.production(func_decl, [kfunc, id, params, opt_return, block]);
    g.production(
        func_decl,
        [kfunc, id, func_type_params, params, opt_return, block],
    );
    g.production(
        method_decl,
        [kfunc, receiver, id, params, opt_return, block],
    );
    g.production(func_decl, [kfunc, id, params, opt_return]);
    g.production(func_decl, [kfunc, id, func_type_params, params, opt_return]);
    g.production(method_decl, [kfunc, receiver, id, params, opt_return]);
    g.production(receiver, [params]);

    g.production(params, [lp, rp]);
    g.production(params, [lp, param_items, rp]);
    g.production(params, [lp, param_items, comma, rp]);
    g.production(param_items, [param]);
    g.production(param_items, [param_items, comma, param]);
    g.production(param, [id, ty_no_bracket]);
    g.production(param, [id, ls, rs, ty]);
    g.production(param, [id, ls, ellipsis, rs, ty]);
    g.production(param, [id, ls, expr, rs, ty]);
    g.production(param, [id, ls, non_expr_ty, rs, ty]);
    g.production(param, [id, ls, expr, rs]);
    g.production(param, [id, ls, non_expr_ty, rs]);
    g.production(param, [id, ls, postfix, comma, type_arg_list, rs]);
    g.production(param, [id, ls, postfix, comma, type_arg_list, comma, rs]);
    g.production(param, [id, ls, non_expr_ty, comma, type_arg_list, rs]);
    g.production(
        param,
        [id, ls, non_expr_ty, comma, type_arg_list, comma, rs],
    );
    g.production(param, [id, ls, star, postfix, comma, type_arg_list, rs]);
    g.production(param, [id, ellipsis, ty]);
    g.production(param, [ellipsis, ty]);
    g.production(param, [unnamed_param_ty]);

    g.production(opt_return, []);
    g.production(opt_return, [non_paren_ty]);
    g.production(opt_return, [lp, rp]);
    g.production(opt_return, [lp, return_types, rp]);
    g.production(opt_return, [lp, return_types, comma, rp]);
    g.production(return_types, [unnamed_param_ty]);
    g.production(return_types, [return_types, comma, unnamed_param_ty]);
    g.production(return_types, [id, ty_no_bracket]);
    g.production(return_types, [return_types, comma, id, ty_no_bracket]);
    g.production(return_types, [id, ls, rs, ty]);
    g.production(return_types, [return_types, comma, id, ls, rs, ty]);
    g.production(return_types, [id, ls, ellipsis, rs, ty]);
    g.production(
        return_types,
        [return_types, comma, id, ls, ellipsis, rs, ty],
    );
    g.production(return_types, [id, ls, expr, rs, ty]);
    g.production(return_types, [return_types, comma, id, ls, expr, rs, ty]);
    g.production(return_types, [id, ls, expr, rs]);
    g.production(return_types, [return_types, comma, id, ls, expr, rs]);
    g.production(return_types, [id, ls, non_expr_ty, rs]);
    g.production(return_types, [return_types, comma, id, ls, non_expr_ty, rs]);
    g.production(return_types, [id, ls, postfix, comma, type_arg_list, rs]);
    g.production(
        return_types,
        [
            return_types,
            comma,
            id,
            ls,
            postfix,
            comma,
            type_arg_list,
            rs,
        ],
    );
    g.production(
        return_types,
        [id, ls, non_expr_ty, comma, type_arg_list, rs],
    );
    g.production(
        return_types,
        [
            return_types,
            comma,
            id,
            ls,
            non_expr_ty,
            comma,
            type_arg_list,
            rs,
        ],
    );

    g.production(type_decl, [ktype, type_spec]);
    g.production(type_decl, [ktype, lp, rp]);
    g.production(type_decl, [ktype, lp, type_specs, rp]);
    g.production(type_specs, [type_spec]);
    for s in semis {
        g.production(type_specs, [type_specs, s, type_spec]);
        g.production(type_specs, [type_specs, s]);
    }
    g.production(type_spec, [id, ty]);
    g.production(type_spec, [id, type_params, ty]);
    g.production(type_spec, [id, assign, ty]);
    g.production(type_spec, [id, type_params, assign, ty]);

    let complete_non_paren_types = [
        qualified_type,
        generic_type,
        qualified_generic_type,
        pointer_type,
        slice_type,
        array_type,
        map_type,
        chan_type,
        struct_type,
        interface_type,
        func_type,
    ];
    for t in complete_non_paren_types {
        g.production(ty, [t]);
        g.production(ty_c, [t]);
        g.production(non_paren_ty, [t]);
    }
    g.production(ty, [lp, ty, rp]);
    g.production(ty, [ty_bf]);
    g.production(ty_c, [lp, ty, rp]);
    g.production(non_paren_ty, [ty_bf]);

    for t in [
        qualified_type,
        generic_type,
        qualified_generic_type,
        pointer_type,
        pointer_type_bf,
        map_type,
        map_type_bf,
        chan_type,
        chan_type_bf,
        struct_type,
        interface_type,
        func_type,
        func_type_bf,
    ] {
        g.production(ty_no_bracket, [t]);
    }
    g.production(ty_no_bracket, [lp, ty, rp]);

    for t in [
        qualified_type,
        qualified_generic_type,
        pointer_type,
        slice_type,
        array_type,
        map_type,
        chan_type,
        struct_type,
        interface_type,
        func_type,
        ty_bf,
    ] {
        g.production(unnamed_param_ty, [t]);
    }
    g.production(unnamed_param_ty, [lp, ty, rp]);

    g.production(ty_bf, [pointer_type_bf]);
    g.production(ty_bf, [slice_type_bf]);
    g.production(ty_bf, [array_type_bf]);
    g.production(ty_bf, [map_type_bf]);
    g.production(ty_bf, [chan_type_bf]);
    g.production(ty_bf, [func_type_bf]);

    g.production(qualified_type, [id]);
    g.production(qualified_type, [id, dot, id]);
    g.production(type_arg_list, [ty]);
    g.production(type_arg_list, [type_arg_list, comma, ty]);
    g.production(generic_type, [id, ls, type_arg_list, rs]);
    g.production(generic_type, [id, ls, type_arg_list, comma, rs]);
    g.production(qualified_generic_type, [id, dot, id, ls, type_arg_list, rs]);
    g.production(
        qualified_generic_type,
        [id, dot, id, ls, type_arg_list, comma, rs],
    );

    g.production(func_type_params, [ls, func_type_param_list, rs]);
    g.production(func_type_params, [ls, func_type_param_list, comma, rs]);
    g.production(func_type_param_list, [func_type_param]);
    g.production(
        func_type_param_list,
        [func_type_param_list, comma, func_type_param],
    );
    g.production(func_type_param, [id_list, constraint]);
    g.production(func_type_param, [id_list, func_extra_constraint]);
    for extra in [
        pointer_type,
        pointer_type_bf,
        slice_type,
        slice_type_bf,
        array_type,
        array_type_bf,
    ] {
        g.production(func_extra_constraint, [extra]);
        g.production(func_extra_constraint, [extra, pipe, type_elem]);
    }
    g.production(func_extra_constraint, [lp, ty, rp]);
    g.production(func_extra_constraint, [lp, ty, rp, pipe, type_elem]);

    g.production(type_params, [ls, type_param_list, rs]);
    g.production(type_params, [ls, type_param_list, comma, rs]);
    g.production(type_params, [ls, expr, comma, rs]);
    g.production(type_params, [ls, expr, comma, func_type_param_list, rs]);
    g.production(
        type_params,
        [ls, expr, comma, func_type_param_list, comma, rs],
    );
    g.production(type_param_list, [type_param]);
    g.production(type_param_list, [type_param_list, comma, func_type_param]);
    g.production(type_param, [id, constraint]);
    g.production(type_param, [postfix, ls, rs, ty]);
    g.production(type_param, [postfix, ls, rs, ty, pipe, type_elem]);
    g.production(type_param, [index_expr, constraint_head]);
    g.production(type_param, [index_expr, constraint_head, pipe, type_elem]);
    g.production(type_param, [multiplicative, star, non_expr_ty]);
    g.production(
        type_param,
        [multiplicative, star, non_expr_ty, pipe, type_elem],
    );
    g.production(constraint, [constraint_head]);
    g.production(constraint, [constraint, pipe, type_term]);
    for head in [
        qualified_type,
        generic_type,
        qualified_generic_type,
        map_type,
        map_type_bf,
        send_bi_chan,
        send_bi_chan_bf,
        recv_chan,
        recv_chan_bf,
        struct_type,
        interface_type,
        func_type,
        func_type_bf,
    ] {
        g.production(constraint_head, [head]);
    }
    g.production(constraint_head, [ktilde, ty]);
    g.production(type_elem, [type_term]);
    g.production(type_elem, [type_elem, pipe, type_term]);
    g.production(type_term, [ty]);
    g.production(type_term, [ktilde, ty]);

    g.production(pointer_type, [star, ty_c]);
    g.production(pointer_type_bf, [star, ty_bf]);
    g.production(slice_type, [ls, rs, ty_c]);
    g.production(slice_type_bf, [ls, rs, ty_bf]);
    g.production(array_type, [ls, expr, rs, ty_c]);
    g.production(array_type, [ls, ellipsis, rs, ty_c]);
    g.production(array_type_bf, [ls, expr, rs, ty_bf]);
    g.production(array_type_bf, [ls, ellipsis, rs, ty_bf]);
    g.production(map_type, [kmap, ls, ty, rs, ty_c]);
    g.production(map_type_bf, [kmap, ls, ty, rs, ty_bf]);

    for elem in [
        qualified_type,
        generic_type,
        qualified_generic_type,
        pointer_type,
        slice_type,
        array_type,
        map_type,
        send_bi_chan,
        struct_type,
        interface_type,
        func_type,
    ] {
        g.production(chan_non_recv, [elem]);
    }
    g.production(chan_non_recv, [lp, ty, rp]);
    g.production(send_bi_chan, [kchan, chan_non_recv]);
    g.production(send_bi_chan, [kchan, chan_arrow, ty_c]);
    g.production(recv_chan, [chan_arrow, kchan, ty_c]);
    g.production(chan_type, [send_bi_chan]);
    g.production(chan_type, [recv_chan]);

    for elem in [
        pointer_type_bf,
        slice_type_bf,
        array_type_bf,
        map_type_bf,
        send_bi_chan_bf,
        func_type_bf,
    ] {
        g.production(send_bi_chan_bf, [kchan, elem]);
    }
    g.production(send_bi_chan_bf, [kchan, chan_arrow, ty_bf]);
    g.production(recv_chan_bf, [chan_arrow, kchan, ty_bf]);
    g.production(chan_type_bf, [send_bi_chan_bf]);
    g.production(chan_type_bf, [recv_chan_bf]);

    g.production(func_type_bf, [kfunc, params]);
    for t in complete_non_paren_types {
        g.production(func_type, [kfunc, params, t]);
    }
    g.production(func_type_bf, [kfunc, params, ty_bf]);
    g.production(func_type, [kfunc, params, lp, rp]);
    g.production(func_type, [kfunc, params, lp, return_types, rp]);
    g.production(func_type, [kfunc, params, lp, return_types, comma, rp]);

    // Types guaranteed disjoint from `expr` when parenthesized as `(T)(x)`.
    for t in [
        slice_type,
        slice_type_bf,
        array_type,
        array_type_bf,
        map_type,
        map_type_bf,
        send_bi_chan,
        send_bi_chan_bf,
        recv_chan,
        recv_chan_bf,
        struct_type,
        interface_type,
        func_type,
        func_type_bf,
    ] {
        g.production(non_expr_ty, [t]);
    }
    g.production(non_expr_ty, [star, non_expr_ty]);

    g.production(struct_type, [kstruct, lb, field_decls, rb]);
    g.production(field_decls, []);
    g.production(field_decls, [field_decl]);
    for s in semis {
        g.production(field_decls, [field_decls, s, field_decl]);
        g.production(field_decls, [field_decls, s]);
    }
    g.production(field_decl, [id]);
    g.production(field_decl, [id, string]);
    g.production(field_decl, [id, dot, id]);
    g.production(field_decl, [id, dot, id, string]);
    g.production(field_decl, [qualified_generic_type]);
    g.production(field_decl, [qualified_generic_type, string]);
    for embedded in [qualified_type, generic_type, qualified_generic_type] {
        g.production(field_decl, [star, embedded]);
        g.production(field_decl, [star, embedded, string]);
    }
    g.production(field_decl, [id, ty_no_bracket]);
    g.production(field_decl, [id, ty_no_bracket, string]);
    g.production(field_decl, [id, ls, rs, ty]);
    g.production(field_decl, [id, ls, rs, ty, string]);
    g.production(field_decl, [id, ls, ellipsis, rs, ty]);
    g.production(field_decl, [id, ls, ellipsis, rs, ty, string]);
    g.production(field_decl, [id, ls, expr, rs, ty]);
    g.production(field_decl, [id, ls, expr, rs, ty, string]);
    g.production(field_decl, [id, ls, non_expr_ty, rs, ty]);
    g.production(field_decl, [id, ls, non_expr_ty, rs, ty, string]);
    g.production(field_decl, [id, ls, expr, rs]);
    g.production(field_decl, [id, ls, expr, rs, string]);
    g.production(field_decl, [id, ls, non_expr_ty, rs]);
    g.production(field_decl, [id, ls, non_expr_ty, rs, string]);
    g.production(field_decl, [id, ls, postfix, comma, type_arg_list, rs]);
    g.production(
        field_decl,
        [id, ls, postfix, comma, type_arg_list, rs, string],
    );
    g.production(
        field_decl,
        [id, ls, postfix, comma, type_arg_list, comma, rs],
    );
    g.production(
        field_decl,
        [id, ls, postfix, comma, type_arg_list, comma, rs, string],
    );
    g.production(field_decl, [id, ls, non_expr_ty, comma, type_arg_list, rs]);
    g.production(
        field_decl,
        [id, ls, non_expr_ty, comma, type_arg_list, rs, string],
    );
    g.production(field_decl, [id, comma, id_list, ty]);
    g.production(field_decl, [id, comma, id_list, ty, string]);

    g.production(interface_type, [kinterface, lb, method_specs, rb]);
    g.production(method_specs, []);
    g.production(method_specs, [method_spec]);
    for s in semis {
        g.production(method_specs, [method_specs, s, method_spec]);
        g.production(method_specs, [method_specs, s]);
    }
    g.production(method_spec, [id, params]);
    g.production(method_spec, [id, params, non_paren_ty]);
    g.production(method_spec, [id, params, lp, rp]);
    g.production(method_spec, [id, params, lp, return_types, rp]);
    g.production(method_spec, [id, params, lp, return_types, comma, rp]);
    g.production(method_spec, [type_elem]);

    g.production(var_decl, [kvar, var_spec]);
    g.production(var_decl, [kvar, lp, rp]);
    g.production(var_decl, [kvar, lp, var_specs, rp]);
    g.production(var_specs, [var_spec]);
    for s in semis {
        g.production(var_specs, [var_specs, s, var_spec]);
        g.production(var_specs, [var_specs, s]);
    }
    g.production(var_spec, [id_list, ty]);
    g.production(var_spec, [id_list, assign, expr_list]);
    g.production(var_spec, [id_list, ty, assign, expr_list]);

    g.production(const_decl, [kconst, const_spec]);
    g.production(const_decl, [kconst, lp, rp]);
    g.production(const_decl, [kconst, lp, const_specs, rp]);
    g.production(const_specs, [const_spec]);
    for s in semis {
        g.production(const_specs, [const_specs, s, const_spec]);
        g.production(const_specs, [const_specs, s]);
    }
    g.production(const_spec, [id_list]);
    g.production(const_spec, [id_list, assign, expr_list]);
    g.production(const_spec, [id_list, ty, assign, expr_list]);

    g.production(block, [lb, stmts, rb]);
    g.production(stmts, []);
    g.production(stmts, [stmts_open]);
    g.production(stmts, [stmts_sep]);
    g.production(stmts_sep, [explicit_semi]);
    g.production(stmts_sep, [stmts_sep, explicit_semi]);
    g.production(stmts_sep, [stmts_open, explicit_semi]);
    g.production(stmts_sep, [stmts_open, newline_semi]);

    let stmt_kinds = [
        block,
        var_decl,
        const_decl,
        type_decl,
        short_var_decl,
        assign_stmt,
        inc_dec_stmt,
        send_stmt,
        return_stmt,
        if_stmt,
        for_stmt,
        switch_stmt,
        select_stmt,
        defer_stmt,
        go_stmt,
        break_stmt,
        continue_stmt,
        goto_stmt,
        fallthrough_stmt,
        labeled_stmt,
        expr_stmt,
    ];
    for s in stmt_kinds {
        g.production(stmt, [s]);
        g.production(stmts_open, [s]);
        g.production(stmts_open, [stmts_sep, s]);
    }

    g.production(id_list, [id]);
    g.production(id_list, [id_list, comma, id]);
    g.production(unary_list, [unary]);
    g.production(unary_list, [unary_list, comma, unary]);
    g.production(cond_unary_list, [cond_unary]);
    g.production(cond_unary_list, [cond_unary_list, comma, cond_unary]);
    g.production(expr_list, [expr]);
    g.production(expr_list, [expr_list, comma, expr]);
    g.production(cond_expr_list, [cond_expr]);
    g.production(cond_expr_list, [cond_expr_list, comma, cond_expr]);

    let assign_ops = [
        assign,
        plus_assign,
        minus_assign,
        star_assign,
        slash_assign,
        percent_assign,
        and_assign,
        or_assign,
        xor_assign,
        shl_assign,
        shr_assign,
        and_not_assign,
    ];
    g.production(short_var_decl, [unary, walrus, expr]);
    g.production(short_var_decl, [unary, walrus, expr, comma, expr_list]);
    g.production(short_var_decl, [unary, comma, unary_list, walrus, expr]);
    g.production(
        short_var_decl,
        [unary, comma, unary_list, walrus, expr, comma, expr_list],
    );
    g.production(
        cond_short_var_decl,
        [cond_unary_list, walrus, cond_expr_list],
    );
    for op in assign_ops {
        g.production(assign_stmt, [unary, op, expr]);
        g.production(assign_stmt, [unary, op, expr, comma, expr_list]);
        g.production(assign_stmt, [unary, comma, unary_list, op, expr]);
        g.production(
            assign_stmt,
            [unary, comma, unary_list, op, expr, comma, expr_list],
        );
        g.production(cond_assign_stmt, [cond_unary_list, op, cond_expr_list]);
    }
    g.production(cond_inc_dec_stmt, [cond_expr, inc]);
    g.production(cond_inc_dec_stmt, [cond_expr, dec]);
    g.production(cond_send_stmt, [cond_expr, chan_arrow, cond_expr]);

    for s in [
        cond_short_var_decl,
        cond_assign_stmt,
        cond_inc_dec_stmt,
        cond_send_stmt,
        cond_expr,
    ] {
        g.production(cond_simple_stmt, [s]);
    }
    g.production(opt_cond_simple_stmt, []);
    g.production(opt_cond_simple_stmt, [cond_simple_stmt]);
    g.production(opt_cond_expr, []);
    g.production(opt_cond_expr, [cond_expr]);

    g.production(inc_dec_stmt, [expr, inc]);
    g.production(inc_dec_stmt, [expr, dec]);
    g.production(send_stmt, [expr, chan_arrow, expr]);

    g.production(return_stmt, [kreturn]);
    g.production(return_stmt, [kreturn, expr]);
    g.production(return_stmt, [kreturn, expr, comma, expr_list]);

    g.production(if_stmt, [kif, cond_expr, block]);
    g.production(if_stmt, [kif, cond_expr, block, kelse, block]);
    g.production(if_stmt, [kif, cond_expr, block, kelse, if_stmt]);
    for s in semis {
        g.production(if_stmt, [kif, cond_simple_stmt, s, cond_expr, block]);
        g.production(
            if_stmt,
            [kif, cond_simple_stmt, s, cond_expr, block, kelse, block],
        );
        g.production(
            if_stmt,
            [kif, cond_simple_stmt, s, cond_expr, block, kelse, if_stmt],
        );
    }

    g.production(for_stmt, [kfor, block]);
    g.production(for_stmt, [kfor, cond_expr, block]);
    g.production(
        for_stmt,
        [
            kfor,
            opt_cond_simple_stmt,
            explicit_semi,
            opt_cond_expr,
            explicit_semi,
            opt_cond_simple_stmt,
            block,
        ],
    );
    g.production(
        for_stmt,
        [kfor, cond_unary_list, walrus, krange, cond_expr, block],
    );
    g.production(
        for_stmt,
        [kfor, cond_unary_list, assign, krange, cond_expr, block],
    );
    g.production(for_stmt, [kfor, krange, cond_expr, block]);

    g.production(switch_stmt, [kswitch, cond_expr, lb, case_clauses, rb]);
    g.production(switch_stmt, [kswitch, lb, case_clauses, rb]);
    g.production(
        switch_stmt,
        [kswitch, type_switch_guard, lb, type_switch_clauses, rb],
    );
    for s in semis {
        g.production(
            switch_stmt,
            [
                kswitch,
                cond_simple_stmt,
                s,
                type_switch_guard,
                lb,
                type_switch_clauses,
                rb,
            ],
        );
        g.production(
            switch_stmt,
            [
                kswitch,
                cond_simple_stmt,
                s,
                opt_cond_expr,
                lb,
                case_clauses,
                rb,
            ],
        );
    }
    g.production(case_clauses, []);
    g.production(case_clauses, [case_clauses, case_clause]);
    g.production(case_clause, [kcase, expr_list, colon, stmts]);
    g.production(case_clause, [kdefault, colon, stmts]);
    g.production(type_switch_clauses, []);
    g.production(
        type_switch_clauses,
        [type_switch_clauses, type_switch_clause],
    );
    g.production(type_switch_clause, [kcase, type_case_list, colon, stmts]);
    g.production(type_switch_clause, [kdefault, colon, stmts]);
    g.production(type_case_list, [ty]);
    g.production(type_case_list, [ty, comma, type_case_list]);
    g.production(type_switch_guard, [cond_postfix, dot, lp, ktype, rp]);
    g.production(
        type_switch_guard,
        [cond_unary_list, walrus, cond_postfix, dot, lp, ktype, rp],
    );

    g.production(select_stmt, [kselect, lb, comm_clauses, rb]);
    g.production(comm_clauses, []);
    g.production(comm_clauses, [comm_clauses, comm_clause]);
    g.production(comm_clause, [kcase, send_stmt, colon, stmts]);
    g.production(comm_clause, [kcase, short_var_decl, colon, stmts]);
    g.production(comm_clause, [kcase, assign_stmt, colon, stmts]);
    g.production(comm_clause, [kcase, expr, colon, stmts]);
    g.production(comm_clause, [kdefault, colon, stmts]);

    g.production(defer_stmt, [kdefer, call_expr]);
    g.production(go_stmt, [kgo, call_expr]);
    g.production(break_stmt, [kbreak]);
    g.production(break_stmt, [kbreak, id]);
    g.production(continue_stmt, [kcontinue]);
    g.production(continue_stmt, [kcontinue, id]);
    g.production(goto_stmt, [kgoto, id]);
    g.production(fallthrough_stmt, [kfallthrough]);
    g.production(labeled_stmt, [id, colon, stmt]);
    g.production(labeled_stmt, [id, colon]);
    g.production(expr_stmt, [expr]);

    g.production(expr, [logical_and]);
    g.production(expr, [expr, or, logical_and]);
    g.production(logical_and, [comparison]);
    g.production(logical_and, [logical_and, and, comparison]);
    g.production(comparison, [additive]);
    for op in [eq, neq, lt, lte, gt, gte] {
        g.production(comparison, [comparison, op, additive]);
    }
    g.production(additive, [multiplicative]);
    for op in [plus, minus, pipe, caret] {
        g.production(additive, [additive, op, multiplicative]);
    }
    g.production(multiplicative, [unary]);
    for op in [star, slash, percent, shl, shr, amp, and_not] {
        g.production(multiplicative, [multiplicative, op, unary]);
    }
    g.production(unary, [postfix]);
    for atom in [number, rune] {
        g.production(unary, [atom]);
    }
    for op in [not, minus, plus, star, amp, caret, chan_arrow] {
        g.production(unary, [op, unary]);
    }

    g.production(cond_expr, [cond_and]);
    g.production(cond_expr, [cond_expr, or, cond_and]);
    g.production(cond_and, [cond_comparison]);
    g.production(cond_and, [cond_and, and, cond_comparison]);
    g.production(cond_comparison, [cond_additive]);
    for op in [eq, neq, lt, lte, gt, gte] {
        g.production(cond_comparison, [cond_comparison, op, cond_additive]);
    }
    g.production(cond_additive, [cond_multiplicative]);
    for op in [plus, minus, pipe, caret] {
        g.production(cond_additive, [cond_additive, op, cond_multiplicative]);
    }
    g.production(cond_multiplicative, [cond_unary]);
    for op in [star, slash, percent, shl, shr, amp, and_not] {
        g.production(cond_multiplicative, [cond_multiplicative, op, cond_unary]);
    }
    g.production(cond_unary, [cond_postfix]);
    for atom in [number, rune] {
        g.production(cond_unary, [atom]);
    }
    for op in [not, minus, plus, star, amp, caret, chan_arrow] {
        g.production(cond_unary, [op, cond_unary]);
    }

    // Condition postfix: identical to postfix except NO unparenthesized named composite literals.
    g.production(cond_postfix, [id]);
    g.production(cond_postfix, [string]);
    g.production(cond_postfix, [composite_lit]);
    g.production(cond_postfix, [func_lit]);
    g.production(cond_postfix, [conversion_expr]);
    g.production(cond_postfix, [lp, expr, rp]);
    g.production(cond_postfix, [cond_postfix, args]);
    g.production(cond_postfix, [cond_postfix, dot, id]);
    g.production(cond_postfix, [cond_postfix, dot, lp, ty, rp]);
    g.production(cond_postfix, [cond_postfix, dot, lp, dot, dot, dot, rp]);
    g.production(cond_postfix, [cond_postfix, ls, expr, rs]);
    g.production(cond_postfix, [cond_postfix, ls, non_expr_ty, rs]);
    g.production(
        cond_postfix,
        [cond_postfix, ls, postfix, comma, type_arg_list, rs],
    );
    g.production(
        cond_postfix,
        [cond_postfix, ls, postfix, comma, type_arg_list, comma, rs],
    );
    g.production(
        cond_postfix,
        [cond_postfix, ls, non_expr_ty, comma, type_arg_list, rs],
    );
    g.production(
        cond_postfix,
        [
            cond_postfix,
            ls,
            non_expr_ty,
            comma,
            type_arg_list,
            comma,
            rs,
        ],
    );
    g.production(
        cond_postfix,
        [cond_postfix, ls, star, postfix, comma, type_arg_list, rs],
    );
    g.production(cond_postfix, [cond_postfix, ls, expr, colon, expr, rs]);
    g.production(cond_postfix, [cond_postfix, ls, colon, expr, rs]);
    g.production(cond_postfix, [cond_postfix, ls, expr, colon, rs]);
    g.production(cond_postfix, [cond_postfix, ls, colon, rs]);
    g.production(
        cond_postfix,
        [cond_postfix, ls, expr, colon, expr, colon, expr, rs],
    );
    g.production(
        cond_postfix,
        [cond_postfix, ls, colon, expr, colon, expr, rs],
    );

    // Full expression postfix: allows named composite literals (and indexing/slicing/methods on them).
    g.production(postfix, [id]);
    g.production(postfix, [string]);
    g.production(postfix, [composite_lit]);
    g.production(postfix, [named_composite_lit]);
    g.production(postfix, [func_lit]);
    g.production(postfix, [conversion_expr]);
    g.production(postfix, [call_expr]);
    g.production(postfix, [selector_expr]);
    g.production(postfix, [index_expr]);
    g.production(postfix, [index_list_expr]);
    g.production(postfix, [slice_expr]);
    g.production(postfix, [type_assertion]);
    g.production(postfix, [lp, expr, rp]);
    g.production(call_expr, [postfix, args]);
    g.production(selector_expr, [postfix, dot, id]);
    g.production(type_assertion, [postfix, dot, lp, ty, rp]);
    g.production(type_assertion, [postfix, dot, lp, dot, dot, dot, rp]);
    g.production(index_expr, [postfix, ls, expr, rs]);
    g.production(index_expr, [postfix, ls, non_expr_ty, rs]);
    g.production(
        index_list_expr,
        [postfix, ls, postfix, comma, type_arg_list, rs],
    );
    g.production(
        index_list_expr,
        [postfix, ls, postfix, comma, type_arg_list, comma, rs],
    );
    g.production(
        index_list_expr,
        [postfix, ls, non_expr_ty, comma, type_arg_list, rs],
    );
    g.production(
        index_list_expr,
        [postfix, ls, non_expr_ty, comma, type_arg_list, comma, rs],
    );
    g.production(
        index_list_expr,
        [postfix, ls, star, postfix, comma, type_arg_list, rs],
    );
    g.production(slice_expr, [postfix, ls, expr, colon, expr, rs]);
    g.production(slice_expr, [postfix, ls, colon, expr, rs]);
    g.production(slice_expr, [postfix, ls, expr, colon, rs]);
    g.production(slice_expr, [postfix, ls, colon, rs]);
    g.production(
        slice_expr,
        [postfix, ls, expr, colon, expr, colon, expr, rs],
    );
    g.production(slice_expr, [postfix, ls, colon, expr, colon, expr, rs]);

    // Explicit type conversions for non-expression types and parenthesized non-expr types.
    for conv_ty in [
        slice_type,
        array_type,
        map_type,
        send_bi_chan,
        struct_type,
        interface_type,
    ] {
        g.production(conversion_expr, [conv_ty, lp, expr, rp]);
        g.production(conversion_expr, [conv_ty, lp, expr, comma, rp]);
    }
    g.production(conversion_expr, [lp, non_expr_ty, rp, lp, expr, rp]);
    g.production(conversion_expr, [lp, non_expr_ty, rp, lp, expr, comma, rp]);

    g.production(args, [lp, rp]);
    g.production(args, [lp, arg_items, rp]);
    g.production(args, [lp, arg_items, comma, rp]);
    g.production(arg_items, [expr]);
    g.production(arg_items, [expr, ellipsis]);
    g.production(arg_items, [arg_items, comma, expr]);
    g.production(arg_items, [arg_items, comma, expr, ellipsis]);
    g.production(arg_items, [non_expr_ty]);
    g.production(arg_items, [arg_items, comma, non_expr_ty]);

    g.production(lit_value, [lb, rb]);
    g.production(lit_value, [lb, lit_elems, rb]);
    g.production(lit_value, [lb, lit_elems, comma, rb]);
    for composite_head in [
        slice_type,
        slice_type_bf,
        array_type,
        array_type_bf,
        map_type,
        map_type_bf,
        struct_type,
    ] {
        g.production(composite_lit, [composite_head, lit_value]);
    }
    for named_head in [id, selector_expr, index_expr, index_list_expr] {
        g.production(named_composite_lit, [named_head, lit_value]);
    }
    g.production(lit_elems, [lit_elem]);
    g.production(lit_elems, [lit_elems, comma, lit_elem]);
    g.production(lit_elem, [expr]);
    g.production(lit_elem, [lit_value]);
    g.production(lit_elem, [expr, colon, expr]);
    g.production(lit_elem, [expr, colon, lit_value]);
    g.production(lit_elem, [lit_value, colon, expr]);
    g.production(lit_elem, [lit_value, colon, lit_value]);

    g.production(func_lit, [kfunc, params, opt_return, block]);

    g.start(source_file);
    g.compile().expect("valid Go grammar")
}

fn identifier_pattern() -> Regex {
    let start = unicode_class(r"[\p{L}_]");
    let cont = unicode_class(r"[\p{L}\p{Nd}_]");
    Regex::sequence([start, cont.zero_or_more()])
}

#[derive(Default)]
struct ByteTrie {
    accept: bool,
    children: BTreeMap<(u8, u8), ByteTrie>,
}

impl ByteTrie {
    fn insert(&mut self, slices: &[(u8, u8)]) {
        if let Some((&first, rest)) = slices.split_first() {
            self.children.entry(first).or_default().insert(rest);
        } else {
            self.accept = true;
        }
    }

    fn to_regex(&self) -> Regex {
        let mut leaves = Vec::new();
        let mut branches = Vec::new();
        for (&(lo, hi), child) in &self.children {
            if child.children.is_empty() && child.accept {
                leaves.push((lo, hi));
            } else {
                branches.push(Regex::sequence([Regex::range(lo, hi), child.to_regex()]));
            }
        }
        if !leaves.is_empty() {
            // Merge adjacent/overlapping single-byte ranges.
            let mut merged: Vec<(u8, u8)> = Vec::new();
            for (lo, hi) in leaves {
                if let Some(last) = merged.last_mut()
                    && lo <= last.1.saturating_add(1)
                {
                    last.1 = last.1.max(hi);
                    continue;
                }
                merged.push((lo, hi));
            }
            branches.insert(0, Regex::Bytes(merged));
        }
        if branches.len() == 1 {
            branches.pop().unwrap()
        } else {
            Regex::choice(branches)
        }
    }
}

fn unicode_class(pattern: &str) -> Regex {
    let hir = regex_syntax::Parser::new()
        .parse(pattern)
        .expect("Unicode identifier property");
    let HirKind::Class(Class::Unicode(class)) = hir.kind() else {
        unreachable!("identifier properties are Unicode classes");
    };
    let mut trie = ByteTrie::default();
    for range in class.iter() {
        for sequence in Utf8Sequences::new(range.start(), range.end()) {
            let pairs: Vec<(u8, u8)> = sequence
                .as_slice()
                .iter()
                .map(|r| (r.start, r.end))
                .collect();
            trie.insert(&pairs);
        }
    }
    trie.to_regex()
}

fn number_pattern() -> Regex {
    let sep = |digit: Regex| {
        Regex::sequence([
            digit.clone(),
            Regex::choice([digit.clone(), Regex::sequence([Regex::byte(b'_'), digit])])
                .zero_or_more(),
        ])
    };
    let opt_lead_sep = |digit: Regex| Regex::sequence([Regex::byte(b'_').optional(), sep(digit)]);

    let dec_digit = Regex::range(b'0', b'9');
    let bin_digit = Regex::range(b'0', b'1');
    let oct_digit = Regex::range(b'0', b'7');
    let hex_digit = Regex::choice([
        dec_digit.clone(),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);

    let dec_digits = sep(dec_digit);
    let hex_digits = sep(hex_digit.clone());
    let imag = Regex::byte(b'i').optional();

    let dec_exp = Regex::sequence([
        Regex::bytes(b"eE"),
        Regex::bytes(b"+-").optional(),
        dec_digits.clone(),
    ]);
    let hex_exp = Regex::sequence([
        Regex::bytes(b"pP"),
        Regex::bytes(b"+-").optional(),
        dec_digits.clone(),
    ]);

    let dec_int = Regex::sequence([dec_digits.clone(), imag.clone()]);
    let bin_int = Regex::sequence([
        Regex::choice([Regex::literal("0b"), Regex::literal("0B")]),
        opt_lead_sep(bin_digit),
        imag.clone(),
    ]);
    let oct_int = Regex::choice([
        Regex::sequence([
            Regex::choice([Regex::literal("0o"), Regex::literal("0O")]),
            opt_lead_sep(oct_digit.clone()),
            imag.clone(),
        ]),
        Regex::sequence([
            Regex::byte(b'0'),
            Regex::byte(b'_').optional(),
            sep(oct_digit),
            imag.clone(),
        ]),
    ]);
    let hex_int = Regex::sequence([
        Regex::choice([Regex::literal("0x"), Regex::literal("0X")]),
        opt_lead_sep(hex_digit.clone()),
        imag.clone(),
    ]);

    let dec_float = Regex::choice([
        Regex::sequence([
            dec_digits.clone(),
            Regex::byte(b'.'),
            dec_digits.clone().optional(),
            dec_exp.clone().optional(),
            imag.clone(),
        ]),
        Regex::sequence([dec_digits.clone(), dec_exp.clone(), imag.clone()]),
        Regex::sequence([
            Regex::byte(b'.'),
            dec_digits,
            dec_exp.optional(),
            imag.clone(),
        ]),
    ]);

    let hex_mantissa = Regex::choice([
        Regex::sequence([
            Regex::byte(b'_').optional(),
            hex_digits.clone(),
            Regex::byte(b'.'),
            hex_digits.clone().optional(),
        ]),
        Regex::sequence([Regex::byte(b'_').optional(), hex_digits.clone()]),
        Regex::sequence([Regex::byte(b'.'), hex_digits]),
    ]);
    let hex_float = Regex::sequence([
        Regex::choice([Regex::literal("0x"), Regex::literal("0X")]),
        hex_mantissa,
        hex_exp,
        imag,
    ]);

    Regex::choice([hex_float, hex_int, bin_int, oct_int, dec_float, dec_int])
}

fn rune_pattern() -> Regex {
    let hex = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let oct = Regex::range(b'0', b'7');
    let escape = Regex::choice([
        Regex::sequence([Regex::byte(b'\\'), Regex::bytes(b"abfnrtv\\'\"")]),
        Regex::sequence([Regex::byte(b'\\'), oct.clone(), oct.clone(), oct]),
        Regex::sequence([Regex::literal("\\x"), hex.clone(), hex.clone()]),
        Regex::sequence([
            Regex::literal("\\u"),
            hex.clone(),
            hex.clone(),
            hex.clone(),
            hex.clone(),
        ]),
        Regex::sequence([
            Regex::literal("\\U"),
            hex.clone(),
            hex.clone(),
            hex.clone(),
            hex.clone(),
            hex.clone(),
            hex.clone(),
            hex.clone(),
            hex,
        ]),
    ]);
    let cont = Regex::range(0x80, 0xBF);
    let utf8_char = Regex::choice([
        // Single ASCII byte except NUL, \, \r, \n, '
        Regex::Bytes(vec![
            (0x01, 0x09),
            (0x0B, 0x0C),
            (0x0E, 0x26),
            (0x28, 0x5B),
            (0x5D, 0x7F),
        ]),
        Regex::sequence([Regex::range(0xC2, 0xDF), cont.clone()]),
        Regex::sequence([Regex::range(0xE0, 0xEF), cont.clone(), cont.clone()]),
        Regex::sequence([Regex::range(0xF0, 0xF4), cont.clone(), cont.clone(), cont]),
    ]);
    Regex::sequence([
        Regex::byte(b'\''),
        Regex::choice([escape, utf8_char]),
        Regex::byte(b'\''),
    ])
}

fn string_pattern() -> Regex {
    let escape = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::choice([
            Regex::range(1, 9),
            Regex::range(11, 12),
            Regex::range(14, 255),
        ]),
    ]);
    let interpreted = Regex::sequence([
        Regex::byte(b'"'),
        Regex::choice([escape, not_bytes(&[0, b'\\', b'\r', b'\n', b'"'])]).zero_or_more(),
        Regex::byte(b'"'),
    ]);
    let raw = Regex::sequence([
        Regex::byte(b'`'),
        not_bytes(&[0, b'`']).zero_or_more(),
        Regex::byte(b'`'),
    ]);
    Regex::choice([interpreted, raw])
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
    fn tables_emit_deterministic_mode_abi() {
        assert!(tables().as_mode_abi().is_some());
        assert!(tables().as_ambiguity_abi().is_none());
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
            "source_file",
            "package_clause",
            "import_declaration",
            "function_declaration",
            "method_declaration",
            "type_declaration",
            "struct_type",
            "interface_type",
            "short_var_declaration",
            "for_statement",
            "if_statement",
            "switch_statement",
            "composite_literal",
            "call_expression",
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
