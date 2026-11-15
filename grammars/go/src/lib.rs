//! A practical Go syntax subset for the table-driven assembly parser.

use std::sync::OnceLock;

use asast_abi::{Grammar, MODE_SWITCH, ModeAction, ModeGrammar};
use asast_grammar::{GrammarBuilder, Limits, OwnedGrammar, Regex};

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
    g.limits(Limits {
        max_lr_items: 4_000_000,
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
    let ktrue = g.terminal("true", Regex::literal("true"), true);
    let kfalse = g.terminal("false", Regex::literal("false"), true);
    let knil = g.terminal("nil", Regex::literal("nil"), true);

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
    g.copy_lexer_mode(asast_grammar::LexerMode::DEFAULT, after_end);
    g.set_token_modes(newline_skip, &[asast_grammar::LexerMode::DEFAULT]);
    g.set_token_modes(multiline_skip, &[asast_grammar::LexerMode::DEFAULT]);
    g.set_token_modes(newline_semi, &[after_end]);

    let ending_tokens = [
        id,
        number,
        string,
        rune,
        ktrue,
        kfalse,
        knil,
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
        ktrue,
        kfalse,
        knil,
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
        g.set_token_modes(terminal, &[asast_grammar::LexerMode::DEFAULT, after_end]);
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
            asast_grammar::LexerMode::DEFAULT,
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
    let semi = g.nonterminal("semicolon", false);
    let pkg_clause = g.nonterminal("package_clause", true);
    let top_items = g.nonterminal("top_level_items", false);
    let top_item = g.nonterminal("top_level_item", false);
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
    let struct_type = g.nonterminal("struct_type", true);
    let field_decls = g.nonterminal("field_declarations", false);
    let field_decl = g.nonterminal("field_declaration", true);
    let interface_type = g.nonterminal("interface_type", true);
    let method_specs = g.nonterminal("method_specs", false);
    let method_spec = g.nonterminal("method_spec", true);
    let var_decl = g.nonterminal("var_declaration", true);
    let const_decl = g.nonterminal("const_declaration", true);
    let var_specs = g.nonterminal("variable_specs", false);
    let const_specs = g.nonterminal("constant_specs", false);
    let type_specs = g.nonterminal("type_specs", false);
    let type_params = g.nonterminal("type_parameters", true);
    let type_param_list = g.nonterminal("type_parameter_list", false);
    let type_param = g.nonterminal("type_parameter", true);
    let constraint = g.nonterminal("type_constraint", true);
    let constraint_terms = g.nonterminal("constraint_terms", false);
    let ty = g.nonterminal("type", true);
    let qualified_type = g.nonterminal("qualified_type", true);
    let generic_type = g.nonterminal("generic_type", true);
    let pointer_type = g.nonterminal("pointer_type", true);
    let slice_type = g.nonterminal("slice_type", true);
    let array_type = g.nonterminal("array_type", true);
    let map_type = g.nonterminal("map_type", true);
    let chan_type = g.nonterminal("channel_type", true);
    let func_type = g.nonterminal("function_type", true);

    let block = g.nonterminal("block", true);
    let stmts = g.nonterminal("statements", false);
    let stmt = g.nonterminal("statement", false);
    let short_var_decl = g.nonterminal("short_var_declaration", true);
    let cond_short_var_decl = g.nonterminal("condition_short_var_declaration", true);
    let cond_assign_stmt = g.nonterminal("condition_assignment_statement", true);
    let cond_expr_list = g.nonterminal("condition_expression_list", false);
    let id_list = g.nonterminal("identifier_list", false);
    let expr_list = g.nonterminal("expression_list", false);
    let assign_stmt = g.nonterminal("assignment_statement", true);
    let assign_op = g.nonterminal("assignment_operator", false);
    let inc_dec_stmt = g.nonterminal("inc_dec_statement", true);
    let send_stmt = g.nonterminal("send_statement", true);
    let return_stmt = g.nonterminal("return_statement", true);
    let if_stmt = g.nonterminal("if_statement", true);
    let for_stmt = g.nonterminal("for_statement", true);
    let for_post = g.nonterminal("for_post", false);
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
    let logical_or = g.nonterminal("logical_or_expression", true);
    let logical_and = g.nonterminal("logical_and_expression", true);
    let comparison = g.nonterminal("comparison_expression", true);
    let comp_op = g.nonterminal("comparison_operator", false);
    let additive = g.nonterminal("additive_expression", true);
    let add_op = g.nonterminal("additive_operator", false);
    let multiplicative = g.nonterminal("multiplicative_expression", true);
    let mul_op = g.nonterminal("multiplicative_operator", false);
    let unary = g.nonterminal("unary_expression", true);
    let unary_op = g.nonterminal("unary_operator", false);
    let postfix = g.nonterminal("postfix_expression", true);
    let call_expr = g.nonterminal("call_expression", true);
    let selector_expr = g.nonterminal("selector_expression", true);
    let index_expr = g.nonterminal("index_expression", true);
    let index_list_expr = g.nonterminal("index_list_expression", true);
    let slice_expr = g.nonterminal("slice_expression", true);
    let type_assertion = g.nonterminal("type_assertion", true);
    let primary = g.nonterminal("primary_expression", false);
    let args = g.nonterminal("argument_list", true);
    let arg_items = g.nonterminal("argument_items", false);
    let arg = g.nonterminal("argument", true);
    let composite_lit = g.nonterminal("composite_literal", true);
    let named_composite_lit = g.nonterminal("named_composite_literal", true);
    let lit_elems = g.nonterminal("literal_elements", false);
    let lit_elem = g.nonterminal("literal_element", true);
    let func_lit = g.nonterminal("function_literal", true);
    let cond_expr = g.nonterminal("condition_expression", true);
    let cond_or = g.nonterminal("condition_or_expression", true);
    let cond_and = g.nonterminal("condition_and_expression", true);
    let cond_comparison = g.nonterminal("condition_comparison_expression", true);
    let cond_additive = g.nonterminal("condition_additive_expression", true);
    let cond_multiplicative = g.nonterminal("condition_multiplicative_expression", true);
    let cond_unary = g.nonterminal("condition_unary_expression", true);

    g.production(semi, [explicit_semi]);
    g.production(semi, [newline_semi]);

    g.production(source_file, [pkg_clause, top_items]);
    g.production(source_file, [top_items]);
    g.production(pkg_clause, [kpackage, id, semi]);

    g.production(top_items, []);
    g.production(top_items, [top_item]);
    g.production(top_items, [top_items, semi, top_item]);
    g.production(top_items, [top_items, semi]);
    for item in [
        import_decl,
        func_decl,
        method_decl,
        type_decl,
        var_decl,
        const_decl,
    ] {
        g.production(top_item, [item]);
    }

    g.production(import_decl, [kimport, import_spec]);
    g.production(import_decl, [kimport, lp, import_specs, rp]);
    g.production(import_specs, []);
    g.production(import_specs, [import_specs, import_spec]);
    g.production(import_specs, [import_specs, import_spec, semi]);
    g.production(import_spec, [string]);
    g.production(import_spec, [id, string]);
    g.production(import_spec, [dot, string]);

    g.production(func_decl, [kfunc, id, params, opt_return, block]);
    g.production(
        func_decl,
        [kfunc, id, type_params, params, opt_return, block],
    );
    g.production(
        method_decl,
        [kfunc, receiver, id, params, opt_return, block],
    );
    g.production(func_decl, [kfunc, id, params]);
    g.production(func_decl, [kfunc, id, type_params, params]);
    g.production(method_decl, [kfunc, receiver, id, params]);
    g.production(receiver, [lp, id, ty, rp]);
    g.production(receiver, [lp, ty, rp]);

    g.production(params, [lp, rp]);
    g.production(params, [lp, param_items, rp]);
    g.production(params, [lp, param_items, comma, rp]);
    g.production(param_items, [param]);
    g.production(param_items, [param_items, comma, param]);
    g.production(param, [id, ty]);
    g.production(param, [id, ellipsis, ty]);
    g.production(param, [ty]);

    g.production(opt_return, []);
    g.production(opt_return, [ty]);
    g.production(opt_return, [lp, return_types, rp]);
    g.production(return_types, [ty]);
    g.production(return_types, [return_types, comma, ty]);
    g.production(return_types, [id, ty]);
    g.production(return_types, [return_types, comma, id, ty]);

    g.production(type_decl, [ktype, id, ty]);
    g.production(type_decl, [ktype, id, type_params, ty]);
    g.production(type_decl, [ktype, id, assign, ty]);
    g.production(type_decl, [ktype, lp, type_specs, rp]);
    g.production(type_specs, [id, ty]);
    g.production(type_specs, [id, type_params, ty]);
    g.production(type_specs, [type_specs, semi, id, ty]);
    g.production(type_specs, [type_specs, semi]);

    g.production(ty, [qualified_type]);
    g.production(generic_type, [id, ls, id, rs]);
    g.production(generic_type, [id, ls, id, comma, id_list, rs]);
    g.production(ty, [generic_type]);
    g.production(ty, [pointer_type]);
    g.production(ty, [slice_type]);
    g.production(ty, [array_type]);
    g.production(ty, [map_type]);
    g.production(ty, [chan_type]);
    g.production(ty, [struct_type]);
    g.production(ty, [interface_type]);
    g.production(ty, [func_type]);

    g.production(qualified_type, [id]);
    g.production(qualified_type, [id, dot, id]);
    g.production(type_params, [ls, type_param_list, rs]);
    g.production(type_params, [ls, type_param_list, comma, rs]);
    g.production(type_param_list, [type_param]);
    g.production(type_param_list, [type_param_list, comma, type_param]);
    g.production(type_param, [id, constraint]);
    g.production(constraint, [id]);
    g.production(constraint, [id, dot, id]);
    g.production(constraint, [kinterface, lb, constraint_terms, rb]);
    g.production(constraint_terms, [id]);
    g.production(constraint_terms, [ktilde, id]);
    g.production(constraint_terms, [constraint_terms, pipe, id]);
    g.production(constraint_terms, [constraint_terms, pipe, ktilde, id]);
    g.production(pointer_type, [star, ty]);
    g.production(slice_type, [ls, rs, ty]);
    g.production(array_type, [ls, number, rs, ty]);
    g.production(array_type, [ls, id, rs, ty]);
    g.production(array_type, [ls, ellipsis, rs, ty]);
    g.production(map_type, [kmap, ls, ty, rs, ty]);
    for elem in [
        qualified_type,
        pointer_type,
        slice_type,
        array_type,
        map_type,
        struct_type,
        interface_type,
    ] {
        g.production(chan_type, [kchan, elem]);
        g.production(chan_type, [kchan, chan_arrow, elem]);
        g.production(chan_type, [chan_arrow, kchan, elem]);
    }
    g.production(func_type, [kfunc, params]);
    g.production(func_type, [kfunc, params, ty]);
    g.production(func_type, [kfunc, params, lp, return_types, rp]);

    g.production(struct_type, [kstruct, lb, field_decls, rb]);
    g.production(field_decls, []);
    g.production(field_decls, [field_decl]);
    g.production(field_decls, [field_decls, semi, field_decl]);
    g.production(field_decls, [field_decls, semi]);
    g.production(field_decl, [id]);
    g.production(field_decl, [id, string]);
    g.production(field_decl, [id, dot, id]);
    g.production(field_decl, [id, dot, id, string]);
    g.production(field_decl, [star, qualified_type]);
    g.production(field_decl, [star, qualified_type, string]);
    g.production(field_decl, [id, ty]);
    g.production(field_decl, [id, ty, string]);
    g.production(field_decl, [id, comma, id, ty]);
    g.production(field_decl, [id, comma, id, ty, string]);

    g.production(interface_type, [kinterface, lb, method_specs, rb]);
    g.production(method_specs, []);
    g.production(method_specs, [method_spec]);
    g.production(method_specs, [method_specs, semi, method_spec]);
    g.production(method_specs, [method_specs, semi]);
    g.production(method_spec, [id, params]);
    g.production(method_spec, [id, params, ty]);
    g.production(method_spec, [id, params, lp, return_types, rp]);
    g.production(method_spec, [qualified_type]);

    g.production(var_decl, [kvar, id, ty]);
    g.production(var_decl, [kvar, id, assign, expr]);
    g.production(var_decl, [kvar, id, ty, assign, expr]);
    g.production(var_decl, [kvar, lp, var_specs, rp]);
    g.production(var_specs, [id, ty]);
    g.production(var_specs, [id, assign, expr]);
    g.production(var_specs, [id, ty, assign, expr]);
    g.production(var_specs, [var_specs, semi, id, ty]);
    g.production(var_specs, [var_specs, semi, id, assign, expr]);
    g.production(var_specs, [var_specs, semi, id, ty, assign, expr]);
    g.production(var_specs, [var_specs, semi]);
    g.production(const_decl, [kconst, id, assign, expr]);
    g.production(const_decl, [kconst, id, ty, assign, expr]);
    g.production(const_decl, [kconst, lp, const_specs, rp]);
    g.production(const_specs, [id, assign, expr]);
    g.production(const_specs, [id, ty, assign, expr]);
    g.production(const_specs, [const_specs, semi, id, assign, expr]);
    g.production(const_specs, [const_specs, semi, id, ty, assign, expr]);
    g.production(const_specs, [const_specs, semi]);

    g.production(block, [lb, stmts, rb]);
    g.production(block, [lb, stmts, semi, rb]);
    g.production(stmts, []);
    g.production(stmts, [stmt]);
    g.production(stmts, [stmts, semi, stmt]);

    for s in [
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
    ] {
        g.production(stmt, [s]);
    }

    g.production(short_var_decl, [id, walrus, expr_list]);
    g.production(short_var_decl, [id, comma, id_list, walrus, expr_list]);
    g.production(id_list, [id]);
    g.production(id_list, [id_list, comma, id]);
    g.production(expr_list, [expr]);
    g.production(expr_list, [expr_list, comma, expr]);
    g.production(cond_expr_list, [cond_expr]);
    g.production(cond_expr_list, [cond_expr_list, comma, cond_expr]);
    g.production(cond_short_var_decl, [id, walrus, cond_expr_list]);
    g.production(
        cond_short_var_decl,
        [id, comma, id_list, walrus, cond_expr_list],
    );
    g.production(cond_assign_stmt, [postfix, assign_op, cond_expr]);
    g.production(
        cond_assign_stmt,
        [id, comma, id_list, assign, cond_expr_list],
    );

    g.production(assign_stmt, [unary, assign_op, expr]);
    g.production(assign_stmt, [id, comma, id_list, assign, expr_list]);
    g.production(assign_stmt, [selector_expr, comma, id, assign, expr_list]);
    g.production(
        assign_stmt,
        [index_expr, comma, index_expr, assign, expr_list],
    );
    for op in [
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
    ] {
        g.production(assign_op, [op]);
    }

    g.production(inc_dec_stmt, [postfix, inc]);
    g.production(inc_dec_stmt, [postfix, dec]);
    g.production(send_stmt, [postfix, chan_arrow, expr]);

    g.production(return_stmt, [kreturn]);
    g.production(return_stmt, [kreturn, expr_list]);

    g.production(if_stmt, [kif, cond_expr, block]);
    g.production(if_stmt, [kif, cond_expr, block, kelse, block]);
    g.production(if_stmt, [kif, cond_expr, block, kelse, if_stmt]);
    g.production(if_stmt, [kif, cond_assign_stmt, semi, cond_expr, block]);
    g.production(
        if_stmt,
        [kif, cond_assign_stmt, semi, cond_expr, block, kelse, block],
    );
    g.production(
        if_stmt,
        [
            kif,
            cond_assign_stmt,
            semi,
            cond_expr,
            block,
            kelse,
            if_stmt,
        ],
    );
    g.production(if_stmt, [kif, cond_short_var_decl, semi, cond_expr, block]);
    g.production(
        if_stmt,
        [
            kif,
            cond_short_var_decl,
            semi,
            cond_expr,
            block,
            kelse,
            block,
        ],
    );
    g.production(
        if_stmt,
        [
            kif,
            cond_short_var_decl,
            semi,
            cond_expr,
            block,
            kelse,
            if_stmt,
        ],
    );

    g.production(for_stmt, [kfor, block]);
    g.production(for_stmt, [kfor, cond_expr, block]);
    g.production(
        for_stmt,
        [
            kfor,
            cond_short_var_decl,
            semi,
            cond_expr,
            semi,
            for_post,
            block,
        ],
    );
    g.production(
        for_stmt,
        [
            kfor,
            cond_assign_stmt,
            semi,
            cond_expr,
            semi,
            for_post,
            block,
        ],
    );
    g.production(for_stmt, [kfor, id, walrus, krange, cond_expr, block]);
    g.production(
        for_stmt,
        [kfor, id, comma, id_list, walrus, krange, cond_expr, block],
    );
    g.production(for_stmt, [kfor, krange, cond_expr, block]);
    g.production(for_post, [inc_dec_stmt]);
    g.production(for_post, [cond_assign_stmt]);

    g.production(switch_stmt, [kswitch, cond_expr, lb, case_clauses, rb]);
    g.production(switch_stmt, [kswitch, lb, case_clauses, rb]);
    g.production(
        switch_stmt,
        [kswitch, type_switch_guard, lb, type_switch_clauses, rb],
    );
    g.production(
        switch_stmt,
        [
            kswitch,
            cond_short_var_decl,
            semi,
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
            cond_short_var_decl,
            semi,
            cond_expr,
            lb,
            case_clauses,
            rb,
        ],
    );
    g.production(case_clauses, []);
    g.production(case_clauses, [case_clauses, case_clause]);
    g.production(case_clause, [kcase, expr_list, colon, stmts]);
    g.production(case_clause, [kcase, expr_list, colon, stmts, semi]);
    g.production(case_clause, [kdefault, colon, stmts]);
    g.production(case_clause, [kdefault, colon, stmts, semi]);
    g.production(type_switch_clauses, []);
    g.production(
        type_switch_clauses,
        [type_switch_clauses, type_switch_clause],
    );
    g.production(type_switch_clause, [kcase, type_case_list, colon, stmts]);
    g.production(
        type_switch_clause,
        [kcase, type_case_list, colon, stmts, semi],
    );
    g.production(type_switch_clause, [kdefault, colon, stmts]);
    g.production(type_switch_clause, [kdefault, colon, stmts, semi]);
    g.production(type_case_list, [ty]);
    g.production(type_case_list, [ty, comma, type_case_list]);
    g.production(type_case_list, [knil]);
    g.production(type_switch_guard, [postfix, dot, lp, ktype, rp]);
    g.production(type_switch_guard, [id, walrus, postfix, dot, lp, ktype, rp]);
    g.production(select_stmt, [kselect, lb, comm_clauses, rb]);
    g.production(comm_clauses, []);
    g.production(comm_clauses, [comm_clauses, comm_clause]);
    g.production(comm_clause, [kcase, send_stmt, colon, stmts]);
    g.production(comm_clause, [kcase, send_stmt, colon, stmts, semi]);
    g.production(comm_clause, [kcase, cond_short_var_decl, colon, stmts]);
    g.production(
        comm_clause,
        [kcase, cond_short_var_decl, colon, stmts, semi],
    );
    g.production(comm_clause, [kcase, cond_assign_stmt, colon, stmts]);
    g.production(comm_clause, [kcase, cond_assign_stmt, colon, stmts, semi]);
    g.production(comm_clause, [kcase, expr, colon, stmts]);
    g.production(comm_clause, [kcase, expr, colon, stmts, semi]);
    g.production(comm_clause, [kdefault, colon, stmts]);
    g.production(comm_clause, [kdefault, colon, stmts, semi]);

    g.production(defer_stmt, [kdefer, call_expr]);
    g.production(defer_stmt, [kdefer, func_lit, args]);
    g.production(go_stmt, [kgo, call_expr]);
    g.production(go_stmt, [kgo, func_lit, args]);
    g.production(break_stmt, [kbreak]);
    g.production(break_stmt, [kbreak, id]);
    g.production(continue_stmt, [kcontinue]);
    g.production(continue_stmt, [kcontinue, id]);
    g.production(goto_stmt, [kgoto, id]);
    g.production(fallthrough_stmt, [kfallthrough]);
    g.production(labeled_stmt, [id, colon, stmt]);
    g.production(expr_stmt, [unary]);

    g.production(expr, [logical_or]);
    g.production(logical_or, [logical_and]);
    g.production(logical_or, [logical_or, or, logical_and]);
    g.production(logical_and, [comparison]);
    g.production(logical_and, [logical_and, and, comparison]);
    g.production(comparison, [additive]);
    g.production(comparison, [comparison, comp_op, additive]);
    for op in [eq, neq, lt, lte, gt, gte] {
        g.production(comp_op, [op]);
    }
    g.production(additive, [multiplicative]);
    g.production(additive, [additive, add_op, multiplicative]);
    for op in [plus, minus, pipe, caret] {
        g.production(add_op, [op]);
    }
    g.production(multiplicative, [unary]);
    g.production(multiplicative, [multiplicative, mul_op, unary]);
    for op in [star, slash, percent, shl, shr, amp, and_not] {
        g.production(mul_op, [op]);
    }
    g.production(unary, [postfix]);
    g.production(unary, [primary]);
    g.production(unary, [unary_op, unary]);
    for op in [not, minus, plus, star, amp, caret, chan_arrow] {
        g.production(unary_op, [op]);
    }

    g.production(cond_expr, [cond_or]);
    g.production(cond_or, [cond_and]);
    g.production(cond_or, [cond_or, or, cond_and]);
    g.production(cond_and, [cond_comparison]);
    g.production(cond_and, [cond_and, and, cond_comparison]);
    g.production(cond_comparison, [cond_additive]);
    g.production(cond_comparison, [cond_comparison, comp_op, cond_additive]);
    g.production(cond_additive, [cond_multiplicative]);
    g.production(cond_additive, [cond_additive, add_op, cond_multiplicative]);
    g.production(cond_multiplicative, [cond_unary]);
    g.production(
        cond_multiplicative,
        [cond_multiplicative, mul_op, cond_unary],
    );
    g.production(cond_unary, [postfix]);
    for atom in [number, string, rune, ktrue, kfalse, knil] {
        g.production(cond_unary, [atom]);
    }
    g.production(cond_unary, [composite_lit]);
    g.production(cond_unary, [unary_op, cond_unary]);

    let postfix_identifier = g.production_id(postfix, [id]);
    g.production(postfix, [named_composite_lit, dot, id]);
    g.production(postfix, [call_expr]);
    let postfix_selector = g.production_id(postfix, [selector_expr]);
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
    g.production(index_list_expr, [postfix, ls, id, comma, id_list, rs]);
    g.production(slice_expr, [postfix, ls, expr, colon, expr, rs]);
    g.production(slice_expr, [postfix, ls, colon, expr, rs]);
    g.production(slice_expr, [postfix, ls, expr, colon, rs]);
    g.production(slice_expr, [postfix, ls, colon, rs]);

    g.production(args, [lp, rp]);
    g.production(args, [lp, arg_items, rp]);
    g.production(args, [lp, arg_items, comma, rp]);
    g.production(arg_items, [arg]);
    g.production(arg_items, [arg_items, comma, arg]);
    g.production(arg, [expr]);
    g.production(arg, [expr, ellipsis]);
    g.production(arg, [chan_type]);
    g.production(arg, [slice_type]);
    g.production(arg, [map_type]);

    g.production(primary, [number]);
    g.production(primary, [string]);
    g.production(primary, [rune]);
    g.production(primary, [ktrue]);
    g.production(primary, [kfalse]);
    g.production(primary, [knil]);
    g.production(primary, [composite_lit]);
    g.production(primary, [named_composite_lit]);
    g.production(primary, [func_lit]);

    for composite_head in [slice_type, array_type, map_type, struct_type] {
        g.production(composite_lit, [composite_head, lb, rb]);
        g.production(composite_lit, [composite_head, lb, lit_elems, rb]);
        g.production(composite_lit, [composite_head, lb, lit_elems, comma, rb]);
    }
    for named_head in [id, selector_expr] {
        let empty = g.production_id(named_composite_lit, [named_head, lb, rb]);
        let elems = g.production_id(named_composite_lit, [named_head, lb, lit_elems, rb]);
        let trailing_comma =
            g.production_id(named_composite_lit, [named_head, lb, lit_elems, comma, rb]);
        let parenthesized_literal_rules = [empty, elems, trailing_comma];
        if named_head == id {
            for literal_rule in parenthesized_literal_rules {
                g.allow_conflict(postfix_identifier, literal_rule, lb);
            }
        } else {
            for literal_rule in parenthesized_literal_rules {
                g.allow_conflict(postfix_selector, literal_rule, lb);
            }
        }
    }
    g.production(lit_elems, [lit_elem]);
    g.production(lit_elems, [lit_elems, comma, lit_elem]);
    g.production(lit_elem, [expr]);
    g.production(lit_elem, [id, colon, expr]);
    g.production(lit_elem, [selector_expr, colon, expr]);
    g.production(lit_elem, [string, colon, expr]);
    g.production(lit_elem, [id, colon, lb, rb]);
    g.production(lit_elem, [id, colon, lb, lit_elems, rb]);
    g.production(lit_elem, [id, colon, lb, lit_elems, comma, rb]);
    g.production(lit_elem, [selector_expr, colon, lb, rb]);
    g.production(lit_elem, [selector_expr, colon, lb, lit_elems, rb]);
    g.production(lit_elem, [selector_expr, colon, lb, lit_elems, comma, rb]);
    g.production(lit_elem, [string, colon, lb, rb]);
    g.production(lit_elem, [string, colon, lb, lit_elems, rb]);
    g.production(lit_elem, [string, colon, lb, lit_elems, comma, rb]);
    g.production(lit_elem, [lb, rb]);
    g.production(lit_elem, [lb, lit_elems, rb]);
    g.production(lit_elem, [lb, lit_elems, comma, rb]);
    g.production(primary, [ls, rs, qualified_type, lp, expr, rp]);

    g.production(func_lit, [kfunc, params, opt_return, block]);

    g.start(source_file);
    g.compile().expect("valid Go subset grammar")
}

fn identifier_pattern() -> Regex {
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

fn number_pattern() -> Regex {
    let decimal_digit = Regex::range(b'0', b'9');
    let digits = decimal_digit.clone().one_or_more();
    let exponent = Regex::sequence([
        Regex::choice([Regex::byte(b'e'), Regex::byte(b'E')]),
        Regex::choice([Regex::byte(b'+'), Regex::byte(b'-')]).optional(),
        digits.clone(),
    ]);
    let decimal_float = Regex::choice([
        Regex::sequence([
            digits.clone(),
            Regex::byte(b'.'),
            digits.clone().zero_or_more(),
        ]),
        Regex::sequence([Regex::byte(b'.'), digits.clone()]),
        Regex::sequence([digits.clone(), exponent.clone()]),
        Regex::sequence([
            digits.clone(),
            Regex::byte(b'.'),
            digits.clone().zero_or_more(),
            exponent,
        ]),
        Regex::sequence([
            digits.clone(),
            Regex::byte(b'.'),
            digits.clone().zero_or_more(),
        ]),
    ]);
    let decimal = Regex::sequence([digits.clone(), Regex::byte(b'i').optional()]);
    let hex = Regex::sequence([
        Regex::choice([Regex::literal("0x"), Regex::literal("0X")]),
        Regex::choice([
            Regex::range(b'0', b'9'),
            Regex::range(b'a', b'f'),
            Regex::range(b'A', b'F'),
        ])
        .one_or_more(),
        Regex::byte(b'i').optional(),
    ]);
    let octal = Regex::sequence([
        Regex::byte(b'0'),
        digits.clone(),
        Regex::byte(b'i').optional(),
    ]);
    let binary = Regex::sequence([
        Regex::choice([Regex::literal("0b"), Regex::literal("0B")]),
        Regex::choice([Regex::byte(b'0'), Regex::byte(b'1')]).one_or_more(),
        Regex::byte(b'i').optional(),
    ]);
    Regex::choice([hex, binary, octal, decimal_float, decimal])
}

fn rune_pattern() -> Regex {
    let escape = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::choice([
            Regex::range(1, 9),
            Regex::range(11, 12),
            Regex::range(14, 255),
        ]),
    ]);
    Regex::sequence([
        Regex::byte(b'\''),
        Regex::choice([escape, not_bytes(&[0, b'\\', b'\r', b'\n', b'\''])]),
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
    fn tables_emit_ambiguity_abi() {
        assert!(tables().as_ambiguity_abi().is_some());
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
                unsafe { *g.symbol_flags.add(index) } & asast_abi::SYMBOL_NAMED,
                0,
                "unnamed {name}",
            );
        }
    }
}
