//! A structured C++ grammar for the table-driven Asast parser.

use std::sync::OnceLock;

use asast_abi::{ContextGrammar, Grammar, MODE_POP, MODE_PUSH, ModeAction};
use asast_grammar::{GrammarBuilder, LexerMode, Limits, OwnedGrammar, Regex};

/// Returns immutable grammar tables that remain valid for the life of the process.
pub fn grammar() -> &'static Grammar {
    &context_grammar().modes.common
}

/// Returns grammar tables with scoped class-name classification.
pub fn context_grammar() -> &'static ContextGrammar {
    tables()
        .as_context_abi()
        .expect("C++ class names use ABI3 context tables")
}

/// Returns the owned grammar tables used by the C++ parser.
pub fn tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(|| build().expect("valid C++ grammar tables"))
}

fn build() -> Result<OwnedGrammar, asast_grammar::CompileError> {
    let mut g = GrammarBuilder::new();
    g.merge_compatible_states(true);
    g.limits(Limits {
        max_lr_states: 32_768,
        max_lr_items: 24_000_000,
        ..Limits::default()
    });
    g.skip("whitespace", Regex::bytes(b" \t\r\x0b\x0c").one_or_more());
    let newline_trivia = g.skip("newline_trivia", Regex::byte(b'\n'));
    let continuation = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::byte(b'\r').optional(),
        Regex::byte(b'\n'),
    ]);
    g.skip("line_continuation", continuation.clone());
    let line_comment = Regex::sequence([
        Regex::literal("//"),
        Regex::choice([not_bytes(b"\r\n"), continuation.clone()]).zero_or_more(),
    ]);
    g.skip("line_comment", line_comment.clone());
    let comment_star = Regex::byte(b'*');
    let block_comment = Regex::sequence([
        Regex::literal("/*"),
        Regex::choice([
            not_bytes(b"*"),
            Regex::sequence([comment_star.clone().one_or_more(), not_bytes(b"*/")]),
        ])
        .zero_or_more(),
        comment_star.one_or_more(),
        Regex::byte(b'/'),
    ]);
    g.skip("block_comment", block_comment.clone());

    let mut keyword_tokens = Vec::new();
    let mut keyword = |word: &str| {
        let token = g.terminal(format!("keyword_{word}"), Regex::literal(word), false);
        keyword_tokens.push(token);
        token
    };
    let k_namespace = keyword("namespace");
    let k_module = keyword("module");
    let k_import = keyword("import");
    let k_export = keyword("export");
    let k_using = keyword("using");
    let k_class = keyword("class");
    let k_struct = keyword("struct");
    let k_union = keyword("union");
    let k_enum = keyword("enum");
    let k_public = keyword("public");
    let k_private = keyword("private");
    let k_protected = keyword("protected");
    let k_virtual = keyword("virtual");
    let k_final = keyword("final");
    let k_override = keyword("override");
    let k_explicit = keyword("explicit");
    let k_inline = keyword("inline");
    let k_static = keyword("static");
    let k_friend = keyword("friend");
    let k_new = keyword("new");
    let k_delete = keyword("delete");
    let k_this = keyword("this");
    let k_return = keyword("return");
    let k_co_return = keyword("co_return");
    let k_co_await = keyword("co_await");
    let k_co_yield = keyword("co_yield");
    let k_throw = keyword("throw");
    let k_try = keyword("try");
    let k_catch = keyword("catch");
    let k_sizeof = keyword("sizeof");
    let k_decltype = keyword("decltype");
    let k_if = keyword("if");
    let k_else = keyword("else");
    let k_while = keyword("while");
    let k_do = keyword("do");
    let k_for = keyword("for");
    let k_break = keyword("break");
    let k_continue = keyword("continue");
    let k_goto = keyword("goto");
    let k_switch = keyword("switch");
    let k_case = keyword("case");
    let k_default = keyword("default");
    let k_operator = keyword("operator");
    let k_template = keyword("template");
    let k_typename = keyword("typename");
    let k_typedef = keyword("typedef");
    let k_void = keyword("void");
    let k_bool = keyword("bool");
    let k_char = keyword("char");
    let k_wchar = keyword("wchar_t");
    let k_short = keyword("short");
    let k_int = keyword("int");
    let k_long = keyword("long");
    let k_float = keyword("float");
    let k_double = keyword("double");
    let k_signed = keyword("signed");
    let k_unsigned = keyword("unsigned");
    let k_bitint = keyword("_BitInt");
    let k_auto = keyword("auto");
    let k_const = keyword("const");
    let k_constexpr = keyword("constexpr");
    let k_consteval = keyword("consteval");
    let k_constinit = keyword("constinit");
    let k_extern = keyword("extern");
    let k_noexcept = keyword("noexcept");
    let k_static_assert = keyword("static_assert");
    let k_attribute = keyword("__attribute__");
    let k_static_cast = keyword("static_cast");
    let k_dynamic_cast = keyword("dynamic_cast");
    let k_const_cast = keyword("const_cast");
    let k_reinterpret_cast = keyword("reinterpret_cast");
    let k_true = g.terminal("true", Regex::literal("true"), false);
    let k_false = g.terminal("false", Regex::literal("false"), false);
    let null_pointer = g.terminal("null_pointer_literal", Regex::literal("nullptr"), true);
    let directive = |word: &str| {
        Regex::sequence([
            Regex::byte(b'#'),
            Regex::bytes(b" \t\x0b\x0c").zero_or_more(),
            Regex::literal(word),
        ])
    };
    let pp_include = g.terminal("include_directive_token", directive("include"), false);
    let pp_pragma = g.terminal("pragma_directive_token", directive("pragma"), false);
    let pp_define = g.terminal("define_directive_token", directive("define"), false);
    let pp_undef = g.terminal("undef_directive_token", directive("undef"), false);
    let pp_error = g.terminal("error_directive_token", directive("error"), false);
    let pp_if = g.terminal("if_directive_token", directive("if"), false);
    let pp_ifdef = g.terminal("ifdef_directive_token", directive("ifdef"), false);
    let pp_ifndef = g.terminal("ifndef_directive_token", directive("ifndef"), false);
    let pp_elif = g.terminal("elif_directive_token", directive("elif"), false);
    let pp_else = g.terminal("else_directive_token", directive("else"), false);
    let pp_endif = g.terminal("endif_directive_token", directive("endif"), false);
    let pp_defined = g.terminal("defined", Regex::literal("defined"), false);
    let raw_id = g.terminal("identifier", identifier(), true);
    let pp_id = g.terminal("preprocessor_identifier", identifier(), true);
    let type_id = g.terminal("type_identifier", Regex::choice([]), true);
    let number = g.terminal("number_literal", number(), true);
    let pp_number = g.terminal("preprocessor_number", preprocessing_number(), true);
    let string = g.terminal("string_literal", quoted(b'"'), true);
    let char_lit = g.terminal("char_literal", quoted(b'\''), true);
    let literal_prefix = Regex::choice([Regex::literal("u8"), Regex::bytes(b"uUL")]);
    // Keep separated encoding prefixes out of unresolved macro fragments.
    let invalid_encoded_string = g.terminal(
        "invalid_encoded_string_literal",
        Regex::sequence([
            literal_prefix.clone(),
            Regex::choice([
                Regex::bytes(b" \t\r\n\x0b\x0c"),
                continuation,
                line_comment,
                block_comment,
            ])
            .one_or_more(),
            quoted(b'"'),
        ]),
        true,
    );
    let encoded_string = g.terminal(
        "encoded_string_literal",
        Regex::sequence([literal_prefix.clone(), quoted(b'"')]),
        true,
    );
    let user_defined_string = g.terminal(
        "user_defined_string_literal",
        Regex::sequence([
            literal_prefix.clone().optional(),
            quoted(b'"'),
            identifier(),
        ]),
        true,
    );
    let encoded_char = g.terminal(
        "encoded_char_literal",
        Regex::sequence([literal_prefix, quoted(b'\'')]),
        true,
    );
    let punct = |g: &mut GrammarBuilder, s: &str| g.terminal(s, Regex::literal(s), false);
    let (
        lb,
        rb,
        lp,
        rp,
        semi,
        comma,
        colon,
        scope,
        star,
        amp,
        eq,
        plus,
        minus,
        slash,
        percent,
        bang,
        tilde,
        dot,
        arrow,
        lt,
        gt,
        lbracket,
        rbracket,
    ) = (
        punct(&mut g, "{"),
        punct(&mut g, "}"),
        punct(&mut g, "("),
        punct(&mut g, ")"),
        punct(&mut g, ";"),
        punct(&mut g, ","),
        punct(&mut g, ":"),
        punct(&mut g, "::"),
        punct(&mut g, "*"),
        punct(&mut g, "&"),
        punct(&mut g, "="),
        punct(&mut g, "+"),
        punct(&mut g, "-"),
        punct(&mut g, "/"),
        punct(&mut g, "%"),
        punct(&mut g, "!"),
        punct(&mut g, "~"),
        punct(&mut g, "."),
        punct(&mut g, "->"),
        punct(&mut g, "<"),
        punct(&mut g, ">"),
        punct(&mut g, "["),
        punct(&mut g, "]"),
    );
    let operators = [
        "==", "!=", "<=", ">=", "&&", "||", "++", "--", "+=", "-=", "*=", "/=", "<<", ">>",
    ];
    let mut op = Vec::new();
    for value in operators {
        op.push(punct(&mut g, value));
    }
    let (eqeq, neq, lte, gte, andand, oror, inc, dec, plus_eq, minus_eq, mul_eq, div_eq, shl, shr) = (
        op[0], op[1], op[2], op[3], op[4], op[5], op[6], op[7], op[8], op[9], op[10], op[11],
        op[12], op[13],
    );
    g.prefix_alternative(shr, gt, 1);
    let question = punct(&mut g, "?");
    let spaceship = punct(&mut g, "<=>");

    let pipe = punct(&mut g, "|");
    let caret = punct(&mut g, "^");
    let reflection_operator = punct(&mut g, "^^");
    let hash = punct(&mut g, "#");
    let hashhash = punct(&mut g, "##");
    let ellipsis = punct(&mut g, "...");
    let mut replacement_operators = Vec::new();
    for value in ["%=", "&=", "|=", "^=", "<<=", ">>=", ".*", "->*"] {
        replacement_operators.push(punct(&mut g, value));
    }
    let (dot_star, arrow_star) = (replacement_operators[6], replacement_operators[7]);
    let directive_mode = g.lexer_mode("preprocessor_directive");
    g.copy_lexer_mode(LexerMode::DEFAULT, directive_mode);
    for word in [
        k_namespace,
        k_module,
        k_import,
        k_export,
        k_using,
        k_class,
        k_struct,
        k_union,
        k_enum,
        k_public,
        k_private,
        k_protected,
        k_virtual,
        k_final,
        k_override,
        k_explicit,
        k_inline,
        k_static,
        k_friend,
        k_new,
        k_delete,
        k_this,
        k_return,
        k_co_return,
        k_co_await,
        k_co_yield,
        k_throw,
        k_try,
        k_catch,
        k_sizeof,
        k_decltype,
        k_if,
        k_else,
        k_while,
        k_do,
        k_for,
        k_break,
        k_continue,
        k_goto,
        k_switch,
        k_case,
        k_default,
        k_operator,
        k_template,
        k_typename,
        k_typedef,
        k_void,
        k_bool,
        k_char,
        k_wchar,
        k_short,
        k_int,
        k_long,
        k_float,
        k_double,
        k_signed,
        k_unsigned,
        k_auto,
        k_const,
        k_constexpr,
        k_consteval,
        k_constinit,
        k_extern,
        k_noexcept,
        k_static_assert,
        k_attribute,
        k_static_cast,
        k_dynamic_cast,
        k_const_cast,
        k_reinterpret_cast,
        k_true,
        k_false,
        null_pointer,
        raw_id,
        number,
        invalid_encoded_string,
        user_defined_string,
        newline_trivia,
    ] {
        g.set_token_modes(word, &[LexerMode::DEFAULT]);
    }
    for word in [pp_defined, pp_id, pp_number, hash, hashhash] {
        g.set_token_modes(word, &[directive_mode]);
    }
    let directive_newline = g.terminal("preprocessor_newline", Regex::byte(b'\n'), false);
    g.set_token_modes(directive_newline, &[directive_mode]);
    for start in [
        pp_include, pp_pragma, pp_define, pp_undef, pp_error, pp_if, pp_ifdef, pp_ifndef, pp_elif,
        pp_else, pp_endif,
    ] {
        g.set_token_modes(start, &[LexerMode::DEFAULT]);
        g.mode_action(
            LexerMode::DEFAULT,
            start,
            ModeAction {
                operation: MODE_PUSH,
                target: directive_mode.id(),
            },
        );
    }
    g.mode_action(
        directive_mode,
        directive_newline,
        ModeAction {
            operation: MODE_POP,
            target: 0,
        },
    );

    let source = g.nonterminal("translation_unit", true);
    let items = g.nonterminal("declaration_list", false);
    let item = g.nonterminal("declaration_or_definition", false);
    let template = g.nonterminal("template_declaration", true);
    let constructor_template = g.nonterminal("constructor_template_declaration", true);
    let conversion_template = g.nonterminal("conversion_function_template", true);
    let instantiation = g.nonterminal("template_instantiation", true);
    let instantiation_body = g.nonterminal("template_instantiation_body", false);
    let declaration_modifier = g.nonterminal("unresolved_declaration_modifier", true);
    let template_item = g.nonterminal("template_declaration_body", false);
    let template_parameters = g.nonterminal("template_parameter_list", true);
    let template_parameter = g.nonterminal("template_parameter", true);
    let template_parameter_pack = g.nonterminal("template_parameter_pack", true);
    let unnamed_template_parameter = g.nonterminal("unnamed_template_parameter", true);
    let template_template_header = g.nonterminal("template_template_parameter_header", true);
    let template_template_parameter = g.nonterminal("template_template_parameter", true);
    let template_template_parameter_pack = g.nonterminal("template_template_parameter_pack", true);
    let unnamed_template_template_parameter =
        g.nonterminal("unnamed_template_template_parameter", true);
    let class_name = g.nonterminal("class_name", true);
    let macro_template_parameter = g.nonterminal("unresolved_template_parameter", true);
    let non_type_template_parameter = g.nonterminal("non_type_template_parameter", true);
    let optional_value_default = g.nonterminal("optional_template_value_default", false);
    let template_value_default = g.nonterminal("template_value_default", true);
    let template_value_expr = g.nonterminal("template_value_expression", true);
    let include_directive = g.nonterminal("preprocessor_include", true);
    let pragma_directive = g.nonterminal("preprocessor_pragma", true);
    let preproc_line = g.nonterminal("preprocessor_line", false);
    let preproc_def = g.nonterminal("preprocessor_definition", true);
    let preproc_undef = g.nonterminal("preprocessor_undef", true);
    let preproc_error = g.nonterminal("preprocessor_error", true);
    let preproc_conditional = g.nonterminal("preprocessor_conditional", true);
    let preproc_replacement = g.nonterminal("preprocessor_replacement", true);
    let preproc_token = g.nonterminal("preprocessor_token", true);
    let defined_expr = g.nonterminal("defined_expression", true);
    let header_name = g.nonterminal("header_name", true);
    let header_components = g.nonterminal("header_name_components", false);
    let namespace = g.nonterminal("namespace_definition", true);
    let using_decl = g.nonterminal("using_declaration", true);
    let alias = g.nonterminal("alias_declaration", true);
    let conditional_alias_type = g.nonterminal("conditional_type_descriptor", true);
    let class = g.nonterminal("class_specifier", true);
    let annotated_class_key = g.nonterminal("unresolved_class_key", false);
    let bases = g.nonterminal("base_class_clause", true);
    let optional_bases = g.nonterminal("optional_base_class_clause", false);
    let base = g.nonterminal("base_class", true);
    let template_base = g.nonterminal("template_base_class", true);
    let base_arguments = g.nonterminal("base_class_argument_list", false);
    let members = g.nonterminal("field_declaration_list", false);
    let member = g.nonterminal("field_declaration", false);
    let friend_type = g.nonterminal("friend_type_declaration", true);
    let access = g.nonterminal("access_specifier", true);
    let declaration = g.nonterminal("declaration", true);
    let unresolved_pointer_declaration = g.nonterminal("unresolved_pointer_declaration", true);
    let static_assert = g.nonterminal("static_assert_declaration", true);
    let attribute = g.nonterminal("attribute_specifier", true);
    let annotation = g.nonterminal("annotation", true);
    let type_spec = g.nonterminal("type_specifier", true);
    let type_definition = g.nonterminal("type_definition", true);
    let anonymous_class = g.nonterminal("anonymous_class_specifier", true);
    let elaborated_type = g.nonterminal("elaborated_type_specifier", true);
    let union_specifier = g.nonterminal("union_specifier", true);
    let anonymous_union = g.nonterminal("anonymous_union_specifier", true);
    let enum_specifier = g.nonterminal("enum_specifier", true);
    let enum_name = g.nonterminal("enum_name", true);
    let scoped_enum_key = g.nonterminal("scoped_enum_key", false);
    let attributed_enum_key = g.nonterminal("attributed_enum_key", false);
    let enum_base = g.nonterminal("enum_base_clause", true);
    let anonymous_enum = g.nonterminal("anonymous_enum_specifier", true);
    let enum_body = g.nonterminal("enum_body", false);
    let enumerators = g.nonterminal("enumerator_list", false);
    let enumerator = g.nonterminal("enumerator", true);
    let type_descriptor = g.nonterminal("type_descriptor", true);
    let decltype_specifier = g.nonterminal("decltype_specifier", true);
    let template_type = g.nonterminal("template_type", true);
    let dependent_type = g.nonterminal("dependent_type", true);
    let qualified_type = g.nonterminal("qualified_type", true);
    let unresolved_type = g.nonterminal("unresolved_type_specifier", true);
    let unresolved_template_member_type =
        g.nonterminal("unresolved_template_member_type_specifier", true);
    let unresolved_qualified_member_type =
        g.nonterminal("unresolved_qualified_member_type_specifier", true);
    let bound_member_declaration = g.nonterminal("unresolved_qualified_member_declaration", true);
    let template_member_declarators =
        g.nonterminal("unresolved_template_member_declarator_list", false);
    let template_member_init_decl =
        g.nonterminal("unresolved_template_member_init_declarator", true);
    let template_member_declarator = g.nonterminal("unresolved_template_member_declarator", true);
    let primitive = g.nonterminal("primitive_type", true);
    let declarators = g.nonterminal("init_declarator_list", false);
    let init_decl = g.nonterminal("init_declarator", true);
    let shadowing_declarator = g.nonterminal("shadowing_declarator", true);
    let unresolved_declarators = g.nonterminal("unresolved_init_declarator_list", false);
    let unresolved_init_decl = g.nonterminal("unresolved_init_declarator", true);
    let unresolved_direct_declaration = g.nonterminal("unresolved_direct_list_declaration", true);
    let unresolved_direct_init_decl = g.nonterminal("unresolved_direct_init_declarator", true);
    let unresolved_array_declarator = g.nonterminal("unresolved_array_declarator", true);
    let initializer = g.nonterminal("initializer_list", true);
    let initializer_values = g.nonterminal("initializer_value_list", false);
    let initializer_clause = g.nonterminal("initializer_clause", true);
    let pack_expansion = g.nonterminal("pack_expansion", true);
    let initializer_pair = g.nonterminal("initializer_pair", true);
    let initializer_designator = g.nonterminal("initializer_designator", true);
    let parenthesized_initializer = g.nonterminal("parenthesized_initializer", true);
    let declarator = g.nonterminal("declarator", true);
    let structured_binding = g.nonterminal("structured_binding_declarator", true);
    let binding_identifiers = g.nonterminal("structured_binding_identifier_list", false);
    let parenthesized_declarator = g.nonterminal("parenthesized_declarator", true);
    let qualified_data_declarator = g.nonterminal("qualified_data_declarator", true);
    let pointers = g.nonterminal("pointer_qualifier_list", false);
    let pointer_qualifier = g.nonterminal("pointer_qualifier", false);
    let member_pointer = g.nonterminal("member_pointer_declarator", true);
    let parameters = g.nonterminal("parameter_list", true);
    let params = g.nonterminal("parameter_declaration_list", false);
    let formal_parameter = g.nonterminal("formal_parameter", false);
    let variadic_parameter = g.nonterminal("variadic_parameter", true);
    let variadic_declarator = g.nonterminal("variadic_declarator", true);
    let default_argument = g.nonterminal("default_argument", true);
    let parameter = g.nonterminal("parameter_declaration", true);
    let unresolved_parameter_type = g.nonterminal("unresolved_parameter_type", true);
    let unresolved_return_type = g.nonterminal("unresolved_return_type", true);
    let unresolved_member_type = g.nonterminal("unresolved_member_type", true);
    let unresolved_member_declaration = g.nonterminal("unresolved_member_declaration", true);
    let function = g.nonterminal("function_definition", true);
    let linkage = g.nonterminal("linkage_specification", true);
    let macro_call = g.nonterminal("unresolved_macro_call", true);
    let top_level_macro = g.nonterminal("unresolved_top_level_macro_declaration", true);
    let structured_macro_args = g.nonterminal("unresolved_macro_argument_list", false);
    let keyword_macro_arg = g.nonterminal("macro_keyword_argument", true);
    let type_macro_arg = g.nonterminal("macro_type_argument", true);
    let macro_string = g.nonterminal("unresolved_macro_string", true);
    let macro_definition = g.nonterminal("unresolved_macro_definition", true);
    let macro_statement = g.nonterminal("unresolved_macro_statement", true);
    let macro_declaration = g.nonterminal("unresolved_macro_declaration", true);
    let statement_macro_prefix = g.nonterminal("unresolved_statement_macro_prefix", true);
    let member_macro = g.nonterminal("unresolved_member_macro_declaration", true);
    let declaration_macro_args = g.nonterminal("declaration_macro_argument_list", false);
    let declaration_macro_arg = g.nonterminal("declaration_macro_argument", true);
    let declaration_macro_group = g.nonterminal("declaration_macro_argument_group", true);
    let constructor = g.nonterminal("constructor_definition", true);
    let constructor_declaration = g.nonterminal("constructor_declaration", true);
    let qualified_constructor = g.nonterminal("qualified_constructor_definition", true);
    let constructor_initializers = g.nonterminal("constructor_initializer_list", true);
    let constructor_initializer = g.nonterminal("constructor_initializer", false);
    let member_initializer = g.nonterminal("member_initializer", true);
    let destructor = g.nonterminal("destructor_definition", true);
    let destructor_declaration = g.nonterminal("destructor_declaration", true);
    let qualified_destructor = g.nonterminal("qualified_destructor_definition", true);
    let operator_function = g.nonterminal("operator_function_definition", true);
    let operator_prototype = g.nonterminal("operator_function_declarator", true);
    let operator_name = g.nonterminal("overloaded_operator", true);
    let literal_operator_id = g.nonterminal("literal_operator_id", true);
    let conversion = g.nonterminal("conversion_function_definition", true);
    let conversion_declaration = g.nonterminal("conversion_function_declaration", true);
    let conversion_prototype = g.nonterminal("conversion_function_declarator", true);
    let prototype = g.nonterminal("function_declarator", true);
    let template_declarator = g.nonterminal("template_declarator", true);
    let function_qualifiers = g.nonterminal("function_qualifier_list", false);
    let function_attribute_macro = g.nonterminal("unresolved_function_attribute", true);
    let virtual_specifiers = g.nonterminal("virtual_specifier_sequence", true);
    let noexcept_specifier = g.nonterminal("noexcept_specifier", true);
    let trailing_return = g.nonterminal("trailing_return_type", true);
    let special_function_body = g.nonterminal("function_special_body", true);
    let body = g.nonterminal("compound_statement", true);
    let statements = g.nonterminal("statement_list", false);
    let statement_sequence = g.nonterminal("statement_sequence", false);
    let statement = g.nonterminal("statement", false);
    let matched_statement = g.nonterminal("matched_statement", false);
    let unmatched_statement = g.nonterminal("unmatched_statement", false);
    let non_control_statement = g.nonterminal("non_control_statement", false);
    let expr_stmt = g.nonterminal("expression_statement", true);
    let return_stmt = g.nonterminal("return_statement", true);
    let goto_stmt = g.nonterminal("goto_statement", true);
    let labeled_statement = g.nonterminal("labeled_statement", true);
    let unmatched_labeled_statement = g.nonterminal("unmatched_labeled_statement", true);
    let co_return_stmt = g.nonterminal("co_return_statement", true);
    let coroutine_stmt = g.nonterminal("coroutine_expression_statement", true);
    let do_stmt = g.nonterminal("do_statement", true);
    let throw_stmt = g.nonterminal("throw_statement", true);
    let try_stmt = g.nonterminal("try_statement", true);
    let catch_handlers = g.nonterminal("catch_handler_list", false);
    let catch_clause = g.nonterminal("catch_clause", true);
    let condition = g.nonterminal("condition", false);
    let condition_declaration = g.nonterminal("condition_declaration", true);
    let if_stmt = g.nonterminal("if_statement", true);
    let preprocessor_else_directive = g.nonterminal("preprocessor_else_directive", true);
    let preprocessor_else = g.nonterminal("preprocessor_else", false);
    let unmatched_if = g.nonterminal("unmatched_if_statement", true);
    let if_prefix = g.nonterminal("if_prefix", false);
    let conditional_modifier = g.nonterminal("unresolved_conditional_modifier", true);
    let while_stmt = g.nonterminal("while_statement", true);
    let unmatched_while = g.nonterminal("unmatched_while_statement", true);
    let for_stmt = g.nonterminal("for_statement", true);
    let unmatched_for = g.nonterminal("unmatched_for_statement", true);
    let for_initializer = g.nonterminal("for_initializer", false);
    let range_declaration = g.nonterminal("range_declaration", true);
    let switch_stmt = g.nonterminal("switch_statement", true);
    let switch_sections = g.nonterminal("switch_section_list", false);
    let switch_section = g.nonterminal("switch_section", true);
    let opt_expr = g.nonterminal("optional_expression", false);
    let expr = g.nonterminal("expression", true);
    let comma_expr = g.nonterminal("comma_expression", true);
    let assign = g.nonterminal("assignment_expression", true);
    let conditional = g.nonterminal("conditional_expression", true);
    let logical_or = g.nonterminal("logical_or_expression", true);
    let logical_and = g.nonterminal("logical_and_expression", true);
    let bitwise_or = g.nonterminal("bitwise_or_expression", true);
    let bitwise_xor = g.nonterminal("bitwise_xor_expression", true);
    let bitwise_and = g.nonterminal("bitwise_and_expression", true);
    let equality = g.nonterminal("equality_expression", true);
    let relational = g.nonterminal("relational_expression", true);
    let comparison = g.nonterminal("three_way_comparison_expression", true);
    let shift = g.nonterminal("shift_expression", true);
    let additive = g.nonterminal("additive_expression", true);
    let multiplicative = g.nonterminal("multiplicative_expression", true);
    let pointer_to_member = g.nonterminal("pointer_to_member_expression", true);
    let unary = g.nonterminal("unary_expression", true);
    let co_await_expr = g.nonterminal("co_await_expression", true);
    let co_yield_expr = g.nonterminal("co_yield_expression", true);
    let throw_expr = g.nonterminal("throw_expression", true);
    let reflection_expr = g.nonterminal("reflection_expression", true);
    let sizeof_expr = g.nonterminal("sizeof_expression", true);
    let new_expr = g.nonterminal("new_expression", true);
    let new_prefix = g.nonterminal("new_expression_prefix", false);
    let new_type = g.nonterminal("new_type_id", true);
    let new_array = g.nonterminal("new_declarator", true);
    let new_initializer = g.nonterminal("new_initializer", true);
    let optional_new_initializer = g.nonterminal("optional_new_initializer", false);
    let delete_expr = g.nonterminal("delete_expression", true);
    let postfix = g.nonterminal("postfix_expression", true);
    let primary = g.nonterminal("primary_expression", true);
    let fold = g.nonterminal("fold_expression", true);
    let concatenated_string = g.nonterminal("concatenated_string", true);
    let construction = g.nonterminal("compound_literal_expression", true);
    let value_init = g.nonterminal("value_initialization_expression", true);
    let named_cast = g.nonterminal("cast_expression", true);
    let c_style_cast = g.nonterminal("c_style_cast_expression", true);
    let call = g.nonterminal("call_expression", true);
    let template_id = g.nonterminal("template_id_expression", true);
    let template_type_arguments = g.nonterminal("template_type_argument_list", false);
    let template_type_argument = g.nonterminal("template_type_argument", true);
    let value_template_argument = g.nonterminal("value_template_argument", true);
    let template_pack_expansion = g.nonterminal("template_argument_pack_expansion", true);
    let args = g.nonterminal("argument_list", false);
    let statement_argument = g.nonterminal("compound_statement_argument", true);
    let field = g.nonterminal("field_expression", true);
    let subscript = g.nonterminal("subscript_expression", true);
    let update = g.nonterminal("update_expression", true);
    let lambda = g.nonterminal("lambda_expression", true);
    let lambda_captures = g.nonterminal("lambda_capture_list", true);
    let lambda_capture_items = g.nonterminal("lambda_capture_sequence", false);
    let lambda_capture = g.nonterminal("lambda_capture", true);
    let optional_lambda_parameters = g.nonterminal("optional_lambda_parameter_list", false);
    let id = g.nonterminal("contextual_identifier", false);
    // Prefer virtual specifiers to macro identifiers before a function body.
    let override_specifier_rule = g.production_id(virtual_specifiers, [k_override]);
    let final_specifier_rule = g.production_id(virtual_specifiers, [k_final]);
    let identifier_tokens = [raw_id, k_module, k_import, k_final, k_override];
    let identifier_rules = identifier_tokens.map(|token| {
        g.classify_names(token);
        g.production_id(id, [token])
    });
    let module = g.nonterminal("module_declaration", true);
    let import = g.nonterminal("import_declaration", true);
    let export = g.nonterminal("export_declaration", true);
    let export_body = g.nonterminal("export_declaration_body", false);
    let module_name = g.nonterminal("module_name", true);
    let module_component = g.nonterminal("module_name_component", false);
    let module_target = g.nonterminal("module_target", false);

    let module_component_rules = identifier_tokens
        .into_iter()
        .chain([type_id])
        .map(|token| (token, g.production_id(module_component, [token])))
        .collect::<Vec<_>>();
    for &reduction in &identifier_rules[1..] {
        for &(token, shift) in &module_component_rules {
            g.allow_conflict(reduction, shift, token);
        }
    }
    g.production(module_name, [module_component]);
    g.production(module_name, [module_name, dot, module_component]);
    g.production(module_target, [module_name]);
    g.production(module_target, [module_name, colon, module_name]);
    g.production(module, [k_module, semi]);
    g.production(module, [k_module, module_target, semi]);
    g.production(module, [k_export, k_module, module_target, semi]);
    g.production(module, [k_module, colon, k_private, semi]);
    g.production(import, [k_import, module_target, semi]);
    g.production(import, [k_import, colon, module_name, semi]);
    g.production(import, [k_export, k_import, module_target, semi]);
    g.production(import, [k_export, k_import, colon, module_name, semi]);
    g.production(export, [k_export, export_body]);
    g.production(export, [k_export, lb, items, rb]);
    for node in [
        namespace,
        using_decl,
        alias,
        class,
        declaration,
        type_definition,
        unresolved_pointer_declaration,
        static_assert,
        function,
        operator_function,
        template,
        instantiation,
        linkage,
    ] {
        g.production(export_body, [node]);
    }

    g.production(source, [items]);
    g.production(items, []);
    g.production(items, [items, item]);
    // Keep existing class-member declarations on their original AST paths.
    g.production(item, [unresolved_direct_declaration]);
    for node in [
        module,
        import,
        export,
        namespace,
        using_decl,
        alias,
        macro_call,
        macro_definition,
        top_level_macro,
        class,
        declaration,
        type_definition,
        unresolved_pointer_declaration,
        static_assert,
        function,
        operator_function,
        qualified_constructor,
        qualified_destructor,
        co_return_stmt,
        coroutine_stmt,
        template,
        instantiation,
        preproc_line,
    ] {
        g.production(item, [node]);
    }
    for node in [
        class,
        declaration,
        function,
        operator_function,
        alias,
        qualified_constructor,
        qualified_destructor,
    ] {
        g.production(template_item, [node]);
    }
    g.production(
        template,
        [k_template, lt, template_parameters, gt, template_item],
    );
    g.production(template, [k_template, lt, gt, template_item]);
    for node in [constructor, constructor_declaration] {
        g.production(
            constructor_template,
            [k_template, lt, template_parameters, gt, node],
        );
        g.production(
            constructor_template,
            [
                k_template,
                lt,
                template_parameters,
                gt,
                declaration_modifier,
                node,
            ],
        );
        g.production(
            constructor_template,
            [
                k_template,
                lt,
                template_parameters,
                gt,
                declaration_modifier,
                declaration_modifier,
                node,
            ],
        );
        g.production(member, [declaration_modifier, node]);
    }
    for node in [conversion, conversion_declaration] {
        g.production(
            conversion_template,
            [k_template, lt, template_parameters, gt, node],
        );
    }
    g.production(member, [declaration_modifier, declaration]);
    g.production(template_item, [declaration_modifier, declaration]);
    g.production(declaration, [k_friend, declaration_modifier, declaration]);
    for node in [
        function,
        operator_function,
        conversion,
        conversion_declaration,
        destructor,
        destructor_declaration,
    ] {
        g.production(member, [declaration_modifier, node]);
    }
    g.production(member, [declaration_modifier, preproc_line, member]);
    for node in [function, operator_function] {
        g.production(template_item, [declaration_modifier, node]);
    }
    // Add modifiers in pairs to keep existing single-modifier AST paths unchanged.
    g.production(
        template_item,
        [declaration_modifier, declaration_modifier, template_item],
    );
    g.production(member, [k_static, declaration_modifier, function]);
    g.production(
        operator_function,
        [k_friend, declaration_modifier, operator_function],
    );
    g.production(instantiation, [k_template, instantiation_body]);
    g.production(instantiation_body, [declaration]);
    g.production(instantiation_body, [prototype, semi]);
    for tag in [k_class, k_struct] {
        g.production(instantiation_body, [tag, template_type, semi]);
    }
    g.production(
        instantiation_body,
        [declaration_modifier, instantiation_body],
    );
    // Prefer an existing class name over an annotation before contextual final.
    let class_name_rules = [
        g.production_id(class_name, [id]),
        g.production_id(class_name, [type_id]),
    ];
    let declaration_modifier_rule = g.production_id(declaration_modifier, [id]);
    for parameter_kind in [
        template_parameter,
        template_parameter_pack,
        unnamed_template_parameter,
        non_type_template_parameter,
        macro_template_parameter,
        template_template_parameter,
        template_template_parameter_pack,
        unnamed_template_template_parameter,
    ] {
        g.production(template_parameters, [parameter_kind]);
        g.production(
            template_parameters,
            [template_parameters, comma, parameter_kind],
        );
    }
    g.production(template_parameter, [k_class, id]);
    for parameter_type in [type_spec, unresolved_parameter_type] {
        g.production(
            non_type_template_parameter,
            [parameter_type, declarator, optional_value_default],
        );
        g.production(non_type_template_parameter, [parameter_type, ellipsis]);
        g.production(
            non_type_template_parameter,
            [parameter_type, variadic_declarator],
        );
    }
    g.production(optional_value_default, []);
    let macro_template_parameter_rules = [
        g.production_id(
            macro_template_parameter,
            [id, lp, declaration_macro_args, rp],
        ),
        g.production_id(macro_template_parameter, [id, lp, rp]),
    ];
    g.production(optional_value_default, [template_value_default]);
    g.production(non_type_template_parameter, [primitive]);
    g.production(template_value_default, [eq, template_value_expr]);
    g.production(template_value_default, [eq, initializer]);
    g.production(
        non_type_template_parameter,
        [primitive, template_value_default],
    );
    g.production(
        non_type_template_parameter,
        [template_type, template_value_default],
    );
    g.production(template_parameter, [k_typename, id]);
    g.production(
        template_template_header,
        [k_template, lt, template_parameters, gt],
    );
    for kind in [k_class, k_typename] {
        g.production(template_parameter, [kind, id, eq, type_descriptor]);
        g.production(template_parameter_pack, [kind, ellipsis, id]);
        g.production(unnamed_template_parameter, [kind]);
        g.production(unnamed_template_parameter, [kind, ellipsis]);
        g.production(unnamed_template_parameter, [kind, eq, type_descriptor]);
        g.production(
            template_template_parameter,
            [template_template_header, kind, id],
        );
        g.production(
            template_template_parameter_pack,
            [template_template_header, kind, ellipsis, id],
        );
        g.production(
            unnamed_template_template_parameter,
            [template_template_header, kind],
        );
        g.production(
            unnamed_template_template_parameter,
            [template_template_header, kind, ellipsis],
        );
    }
    g.production(item, [linkage]);
    g.production(linkage, [k_extern, string, function]);
    g.production(linkage, [k_extern, string, declaration]);
    g.production(
        linkage,
        [k_extern, string, function_attribute_macro, declaration],
    );
    g.production(linkage, [k_extern, string, lb, items, rb]);
    for directive in [
        include_directive,
        pragma_directive,
        preproc_def,
        preproc_undef,
        preproc_error,
        preproc_conditional,
    ] {
        g.production(preproc_line, [directive, directive_newline]);
        g.production(source, [items, directive]);
    }
    g.production(include_directive, [pp_include, string]);
    g.production(include_directive, [pp_include, header_name]);
    g.production(include_directive, [pp_include, pp_id]);
    g.production(header_name, [lt, header_components, gt]);
    g.production(header_components, [pp_id]);
    for token in [pp_id, pp_number, slash, dot, minus] {
        g.production(header_components, [header_components, token]);
    }
    g.production(pragma_directive, [pp_pragma, preproc_replacement]);
    g.production(preproc_def, [pp_define, pp_id]);
    g.production(preproc_def, [pp_define, pp_id, preproc_replacement]);
    g.production(preproc_undef, [pp_undef, pp_id]);
    g.production(preproc_error, [pp_error]);
    g.production(preproc_error, [pp_error, preproc_replacement]);
    let preproc_conditional_rules = [
        (pp_if, g.production_id(preproc_conditional, [pp_if, expr])),
        (
            pp_elif,
            g.production_id(preproc_conditional, [pp_elif, expr]),
        ),
        (
            pp_ifdef,
            g.production_id(preproc_conditional, [pp_ifdef, pp_id]),
        ),
        (
            pp_ifndef,
            g.production_id(preproc_conditional, [pp_ifndef, pp_id]),
        ),
        (pp_else, g.production_id(preproc_conditional, [pp_else])),
        (pp_endif, g.production_id(preproc_conditional, [pp_endif])),
    ];
    g.production(preproc_replacement, [preproc_token]);
    g.production(preproc_replacement, [preproc_replacement, preproc_token]);
    for token in [
        pp_id,
        pp_number,
        string,
        char_lit,
        encoded_string,
        encoded_char,
        pp_defined,
        lb,
        rb,
        lp,
        rp,
        semi,
        comma,
        colon,
        scope,
        star,
        amp,
        eq,
        plus,
        minus,
        slash,
        percent,
        bang,
        tilde,
        dot,
        arrow,
        lt,
        gt,
        lbracket,
        rbracket,
        question,
        spaceship,
        pipe,
        caret,
        reflection_operator,
        hash,
        hashhash,
        ellipsis,
    ]
    .into_iter()
    .chain(op)
    .chain(replacement_operators.iter().copied())
    {
        g.production(preproc_token, [token]);
    }
    g.production(namespace, [k_namespace, id, lb, items, rb]);
    g.production(namespace, [k_namespace, lb, items, rb]);
    g.production(namespace, [k_inline, namespace]);
    g.production(using_decl, [k_using, id, scope, id, semi]);
    for name in [id, type_id] {
        g.production(using_decl, [k_using, type_id, scope, name, semi]);
    }
    g.production(using_decl, [k_using, qualified_type, scope, id, semi]);
    g.production(using_decl, [k_using, template_type, scope, id, semi]);
    g.production(using_decl, [k_using, k_namespace, id, semi]);
    g.production(using_decl, [k_using, k_namespace, qualified_type, semi]);
    g.production(alias, [k_using, id, eq, type_descriptor, semi]);
    g.production(alias, [k_using, type_id, eq, type_descriptor, semi]);
    for name in [id, type_id] {
        g.production(alias, [k_using, name, eq, conditional_alias_type]);
    }
    for (directive, condition) in [(pp_if, expr), (pp_ifdef, pp_id), (pp_ifndef, pp_id)] {
        g.production(
            conditional_alias_type,
            [
                directive,
                condition,
                directive_newline,
                type_descriptor,
                semi,
                pp_else,
                directive_newline,
                type_descriptor,
                semi,
                pp_endif,
                directive_newline,
            ],
        );
    }
    let type_descriptor_rules = [
        g.production_id(type_descriptor, [type_spec]),
        g.production_id(type_descriptor, [type_spec, pointers]),
        g.production_id(type_descriptor, [id]),
        g.production_id(type_descriptor, [id, pointers]),
        g.production_id(type_descriptor, [declaration_modifier, primitive, pointers]),
        g.production_id(
            type_descriptor,
            [k_const, declaration_modifier, primitive, pointers],
        ),
    ];
    g.production(type_descriptor, [type_spec, andand]);
    g.production(type_descriptor, [id, andand]);
    for descriptor in [type_spec, id] {
        g.production(type_descriptor, [descriptor, k_const]);
    }
    g.production(type_descriptor, [unresolved_qualified_member_type]);
    g.production(type_descriptor, [unresolved_template_member_type]);
    let unresolved_return_rule = g.production_id(unresolved_return_type, [id]);
    let macro_identifier_rule = g.production_id(macro_call, [id]);
    let macro_arguments_rule = g.production_id(macro_call, [id, lp, args, rp]);
    let empty_macro_arguments_rule = g.production_id(macro_call, [id, lp, rp]);
    let variadic_macro_arguments_rule = g.production_id(macro_call, [id, lp, ellipsis, rp]);
    let structured_macro_call_rule =
        g.production_id(macro_call, [id, lp, structured_macro_args, rp]);
    let top_level_macro_arguments_rule = g.production_id(top_level_macro, [id, lp, args, rp, semi]);
    g.production(top_level_macro, [id, lp, structured_macro_args, rp, semi]);
    g.production(top_level_macro, [id, lp, rp, semi]);
    // Keep two-word calls out of macro definitions with bodies.
    g.production(top_level_macro, [id, lp, id, id, rp]);
    g.production(top_level_macro, [k_static, top_level_macro]);
    g.allow_conflict(unresolved_return_rule, top_level_macro_arguments_rule, lp);
    let mut operator_macro_argument_rule = None;
    for token in keyword_tokens {
        if ![k_module, k_import, k_final, k_override, k_this].contains(&token) {
            let rule = g.production_id(keyword_macro_arg, [token]);
            if token == k_operator {
                operator_macro_argument_rule = Some(rule);
            }
        }
    }
    g.production(type_macro_arg, [type_id]);
    g.production(type_macro_arg, [k_const, qualified_type, pointers]);
    g.production(structured_macro_args, [keyword_macro_arg]);
    g.production(structured_macro_args, [args, comma, keyword_macro_arg]);
    g.production(structured_macro_args, [type_macro_arg]);
    let macro_type_tail_rule =
        g.production_id(structured_macro_args, [args, comma, type_macro_arg]);
    let word_macro_arguments_rule = g.production_id(structured_macro_args, [id, id, string]);
    g.production(structured_macro_args, [postfix, lp, id, colon, expr, rp]);
    for argument in [
        initializer_clause,
        pack_expansion,
        statement_argument,
        keyword_macro_arg,
        type_macro_arg,
    ] {
        g.production(
            structured_macro_args,
            [structured_macro_args, comma, argument],
        );
    }
    g.production(macro_definition, [macro_call, body]);
    g.production(macro_statement, [macro_call, body]);
    let mixed_type_macro_statement_rule = g.production_id(
        macro_statement,
        [id, lp, args, comma, type_macro_arg, rp, semi],
    );
    g.allow_conflict(macro_type_tail_rule, mixed_type_macro_statement_rule, rp);
    g.allow_conflict(class_name_rules[0], declaration_modifier_rule, k_final);
    g.production(
        class,
        [k_class, class_name, optional_bases, lb, members, rb, semi],
    );
    g.production(
        class,
        [k_struct, class_name, optional_bases, lb, members, rb, semi],
    );
    // Keep the class name at child 1 for both early and late binding.
    for tag in [k_class, k_struct] {
        g.production(annotated_class_key, [tag, declaration_modifier]);
    }
    g.production(
        class,
        [
            annotated_class_key,
            class_name,
            optional_bases,
            lb,
            members,
            rb,
            semi,
        ],
    );
    for tag in [k_class, k_struct, annotated_class_key] {
        g.production(
            class,
            [
                tag,
                class_name,
                k_final,
                optional_bases,
                lb,
                members,
                rb,
                semi,
            ],
        );
        g.production(
            class,
            [
                tag,
                class_name,
                k_final,
                optional_bases,
                lb,
                members,
                rb,
                declarators,
                semi,
            ],
        );
        g.production(
            class,
            [
                tag,
                class_name,
                optional_bases,
                lb,
                members,
                rb,
                declarators,
                semi,
            ],
        );
        g.production(
            class,
            [
                tag,
                class_name,
                lt,
                template_type_arguments,
                gt,
                optional_bases,
                lb,
                members,
                rb,
                semi,
            ],
        );
    }
    g.production(optional_bases, []);
    g.production(optional_bases, [bases]);
    g.production(bases, [colon, base]);
    g.production(bases, [bases, comma, base]);
    g.production(base, [id]);
    g.production(base, [type_id]);
    g.production(base, [qualified_type]);
    g.production(base, [template_base]);
    for name in [id, type_id, qualified_type] {
        g.production(template_base, [name, lt, base_arguments, gt]);
        g.production(template_base, [name, lt, gt]);
    }
    g.production(base_arguments, [type_spec]);
    g.production(base_arguments, [base_arguments, comma, type_spec]);
    g.production(base_arguments, [type_spec, pointers]);
    g.production(base_arguments, [base_arguments, comma, type_spec, pointers]);
    let unresolved_base_argument_rules = [
        g.production_id(base_arguments, [id]),
        g.production_id(base_arguments, [base_arguments, comma, id]),
    ];
    for argument in [value_template_argument, template_pack_expansion] {
        g.production(base_arguments, [argument]);
        g.production(base_arguments, [base_arguments, comma, argument]);
    }
    g.production(base, [k_public, id]);
    g.production(base, [k_public, type_id]);
    g.production(base, [k_private, id]);
    g.production(base, [k_private, type_id]);
    g.production(base, [k_protected, id]);
    g.production(base, [k_protected, type_id]);
    g.production(base, [k_virtual, id]);
    g.production(base, [k_virtual, type_id]);
    for visibility in [k_public, k_private, k_protected, k_virtual] {
        g.production(base, [visibility, qualified_type]);
        g.production(base, [visibility, template_base]);
    }
    g.production(members, []);
    g.production(members, [members, member]);
    g.production(member, [access, colon]);
    g.production(member, [class]);
    g.production(member, [declaration]);
    g.production(member, [alias]);
    g.production(member, [type_definition]);
    g.production(member, [using_decl]);
    g.production(member, [static_assert]);
    g.production(member, [function]);
    g.production(member, [constructor]);
    g.production(member, [constructor_declaration]);
    g.production(member, [destructor]);
    g.production(member, [destructor_declaration]);
    g.production(member, [operator_function]);
    g.production(member, [friend_type]);
    for tag in [k_class, k_struct] {
        g.production(friend_type, [k_friend, tag, template_type, semi]);
        g.production(friend_type, [k_friend, tag, qualified_type, semi]);
    }
    g.production(member, [conversion]);
    g.production(member, [conversion_declaration]);
    let nonvirtual_conversion_rules = [
        g.production_id(conversion_prototype, [k_operator, type_descriptor, lp, rp]),
        g.production_id(
            conversion_prototype,
            [k_operator, type_descriptor, lp, rp, function_qualifiers],
        ),
    ];
    g.production(conversion_declaration, [conversion_prototype, semi]);
    g.production(conversion_declaration, [k_explicit, conversion_declaration]);
    g.production(conversion, [k_explicit, conversion]);
    g.production(conversion_declaration, [k_inline, conversion_declaration]);
    g.production(conversion, [k_inline, conversion]);
    for node in [conversion, conversion_declaration] {
        g.production(node, [k_constexpr, node]);
    }
    g.production(
        conversion_prototype,
        [k_operator, type_descriptor, lp, rp, virtual_specifiers],
    );
    g.production(
        conversion_prototype,
        [
            k_operator,
            type_descriptor,
            lp,
            rp,
            function_qualifiers,
            virtual_specifiers,
        ],
    );
    for function_body in [body, special_function_body] {
        g.production(conversion, [conversion_prototype, function_body]);
    }
    g.production(member, [unresolved_member_declaration]);
    g.production(
        unresolved_member_declaration,
        [unresolved_member_type, declarators, semi],
    );
    let unresolved_member_type_rule = g.production_id(unresolved_member_type, [id]);
    g.production(member, [preproc_line]);
    g.production(member, [template]);
    g.production(member, [constructor_template]);
    g.production(member, [conversion_template]);
    g.production(member, [member_macro]);
    g.production(member_macro, [id, lp, declaration_macro_args, rp, semi]);
    let empty_member_macro_rule = g.production_id(member_macro, [id, lp, rp, semi]);
    g.production(declaration_macro_args, [declaration_macro_arg]);
    g.production(
        declaration_macro_args,
        [declaration_macro_args, comma, declaration_macro_arg],
    );
    let expression_macro_arg_rule = g.production_id(declaration_macro_arg, [assign]);
    let macro_type_rule = g.production_id(declaration_macro_arg, [type_spec]);
    let pointer_macro_type_rule = g.production_id(declaration_macro_arg, [type_spec, pointers]);
    g.production(declaration_macro_arg, [declaration_macro_group]);
    g.production(declaration_macro_group, [lp, rp]);
    g.production(declaration_macro_group, [lp, declaration_macro_args, rp]);
    g.production(access, [k_public]);
    g.production(access, [k_private]);
    g.production(access, [k_protected]);

    let primitive_type_rule = g.production_id(type_spec, [primitive]);
    g.production(type_spec, [elaborated_type]);
    let mut class_tag_rules = Vec::new();
    for tag in [k_class, k_struct] {
        for (name, class_name_rule) in [id, type_id].into_iter().zip(class_name_rules) {
            let tag_rule = g.production_id(elaborated_type, [tag, name]);
            for lookahead in [k_final, lb] {
                g.allow_conflict(class_name_rule, tag_rule, lookahead);
            }
            if name == id {
                class_tag_rules.push(tag_rule);
                for lookahead in identifier_tokens.into_iter().chain([type_id]) {
                    g.allow_conflict(declaration_modifier_rule, tag_rule, lookahead);
                }
            }
        }
    }
    let enum_tag_rule = g.production_id(elaborated_type, [k_enum, id]);
    let bound_enum_tag_rule = g.production_id(elaborated_type, [k_enum, type_id]);
    let union_tag_rule = g.production_id(elaborated_type, [k_union, id]);
    let bound_union_tag_rule = g.production_id(elaborated_type, [k_union, type_id]);
    for node in [
        union_specifier,
        anonymous_union,
        anonymous_class,
        enum_specifier,
        anonymous_enum,
    ] {
        g.production(type_spec, [node]);
    }
    for (name, tag_rule) in [(id, union_tag_rule), (type_id, bound_union_tag_rule)] {
        let union_rule = g.production_id(union_specifier, [k_union, name, lb, members, rb]);
        g.allow_conflict(tag_rule, union_rule, lb);
    }
    let enum_name_rules = [
        g.production_id(enum_name, [id]),
        g.production_id(enum_name, [type_id]),
    ];
    let qualified_enum_type_rule = g.production_id(enum_name, [qualified_type]);
    let qualified_enum_name_rule = g.production_id(enum_name, [type_id, scope, id]);
    g.allow_conflict(bound_enum_tag_rule, qualified_enum_name_rule, scope);
    for kind in [k_class, k_struct] {
        g.production(scoped_enum_key, [k_enum, kind]);
    }
    for key in [k_enum, scoped_enum_key, attributed_enum_key] {
        g.production(attributed_enum_key, [key, attribute]);
    }
    let enum_base_rules = [
        g.production_id(enum_base, [colon, type_spec]),
        g.production_id(enum_base, [colon, id]),
    ];
    let mut enum_forward_rules = Vec::new();
    for key in [k_enum, scoped_enum_key, attributed_enum_key] {
        g.production(enum_specifier, [key, enum_name, enum_body]);
        g.production(enum_specifier, [key, enum_name, enum_base, enum_body]);
        enum_forward_rules.push(g.production_id(enum_specifier, [key, enum_name, enum_base]));
    }
    enum_forward_rules.push(g.production_id(enum_specifier, [scoped_enum_key, enum_name]));
    g.production(anonymous_union, [k_union, lb, members, rb]);
    for kind in [k_class, k_struct] {
        g.production(anonymous_class, [kind, lb, members, rb]);
    }
    g.production(anonymous_enum, [k_enum, enum_body]);
    g.production(anonymous_enum, [k_enum, enum_base, enum_body]);
    let enum_body_rules = [
        g.production_id(enum_body, [lb, rb]),
        g.production_id(enum_body, [lb, enumerators, rb]),
        g.production_id(enum_body, [lb, enumerators, comma, rb]),
    ];
    for (tag_rule, name_rule) in [
        (enum_tag_rule, enum_name_rules[0]),
        (bound_enum_tag_rule, enum_name_rules[1]),
    ] {
        for lookahead in [lb, colon] {
            g.allow_conflict(tag_rule, name_rule, lookahead);
        }
    }
    for forward_rule in enum_forward_rules {
        for base_rule in enum_base_rules {
            g.allow_conflict(forward_rule, base_rule, colon);
        }
        for body_rule in enum_body_rules {
            g.allow_conflict(forward_rule, body_rule, lb);
        }
    }
    g.production(enumerators, [enumerator]);
    g.production(enumerators, [enumerators, comma, enumerator]);
    g.production(enumerator, [id]);
    g.production(enumerator, [id, eq, conditional]);
    let known_type_rule = g.production_id(type_spec, [type_id]);
    let dependent_type_spec_rule = g.production_id(type_spec, [dependent_type]);
    let decltype_type_spec_rule = g.production_id(type_spec, [decltype_specifier]);
    g.production(decltype_specifier, [k_decltype, lp, expr, rp]);
    let template_type_spec_rule = g.production_id(type_spec, [template_type]);
    let unresolved_template_member_type_rule =
        g.production_id(unresolved_template_member_type, [template_type, scope, id]);
    g.production(
        unresolved_template_member_type,
        [k_const, unresolved_template_member_type],
    );
    let unresolved_qualified_member_type_rule =
        g.production_id(unresolved_qualified_member_type, [type_id, scope, id]);
    g.allow_conflict(
        known_type_rule,
        unresolved_qualified_member_type_rule,
        scope,
    );
    let bound_template_member_type_rule =
        g.production_id(type_spec, [template_type, scope, type_id]);
    g.allow_conflict(
        template_type_spec_rule,
        unresolved_template_member_type_rule,
        scope,
    );
    g.allow_conflict(
        template_type_spec_rule,
        bound_template_member_type_rule,
        scope,
    );
    let qualified_type_spec_rule = g.production_id(type_spec, [qualified_type]);
    g.production(type_spec, [unresolved_type]);
    g.production(type_spec, [k_auto]);
    g.production(type_spec, [k_const, type_spec]);
    let template_type_rule = g.production_id(template_type, [id, lt, template_type_arguments, gt]);
    let empty_template_type_rule = g.production_id(template_type, [id, lt, gt]);
    let bound_template_type_rule =
        g.production_id(template_type, [type_id, lt, template_type_arguments, gt]);
    let empty_bound_template_type_rule = g.production_id(template_type, [type_id, lt, gt]);
    let qualified_template_type_rule = g.production_id(
        template_type,
        [qualified_type, lt, template_type_arguments, gt],
    );
    let empty_qualified_template_type_rule =
        g.production_id(template_type, [qualified_type, lt, gt]);
    let unresolved_const_type_rule = g.production_id(unresolved_type, [k_const, id]);
    g.production(dependent_type, [k_typename, type_id, scope, id]);
    g.production(dependent_type, [k_typename, template_type, scope, id]);
    g.production(dependent_type, [k_typename, decltype_specifier, scope, id]);
    let nested_dependent_type_rule = g.production_id(dependent_type, [dependent_type, scope, id]);
    for t in [
        k_void, k_bool, k_char, k_wchar, k_short, k_int, k_long, k_float, k_double, k_signed,
        k_unsigned,
    ] {
        let primitive_rule = g.production_id(primitive, [t]);
        let value_init_rule = g.production_id(value_init, [t, lp, rp]);
        g.production(value_init, [t, lp, args, rp]);
        g.allow_conflict(primitive_rule, value_init_rule, lp);
    }
    g.production(value_init, [type_id, lp, rp]);
    let dependent_value_init_rule = g.production_id(value_init, [dependent_type, lp, rp]);
    g.production(value_init, [dependent_type, lp, args, rp]);
    g.allow_conflict(dependent_type_spec_rule, dependent_value_init_rule, lp);
    let bound_template_value_init_rule = g.production_id(
        value_init,
        [type_id, lt, template_type_arguments, gt, lp, rp],
    );
    let empty_bound_template_value_init_rule =
        g.production_id(value_init, [type_id, lt, gt, lp, rp]);
    g.production(primitive, [k_bitint, lp, conditional, rp]);
    for sign in [k_signed, k_unsigned] {
        g.production(primitive, [sign, k_bitint, lp, conditional, rp]);
        for integer in [k_char, k_short, k_int, k_long] {
            g.production(primitive, [sign, integer]);
            g.production(keyword_macro_arg, [sign, integer]);
        }
        g.production(primitive, [sign, k_long, k_long]);
        g.production(keyword_macro_arg, [sign, k_long, k_long]);
    }
    g.production(primitive, [k_long, k_long]);
    g.production(keyword_macro_arg, [k_long, k_long]);
    g.production(primitive, [k_long, k_double]);
    g.production(keyword_macro_arg, [k_long, k_double]);
    for name in [id, type_id] {
        g.production(type_definition, [k_typedef, type_spec, name, semi]);
    }
    g.production(declaration, [type_spec, declarators, semi]);
    g.production(
        declaration,
        [
            unresolved_template_member_type,
            template_member_declarators,
            semi,
        ],
    );
    g.production(
        bound_member_declaration,
        [
            unresolved_qualified_member_type,
            template_member_declarators,
            semi,
        ],
    );
    // A leading name forces a declaration and retains the existing wrapper shape.
    g.production(template_member_declarators, [template_member_init_decl]);
    g.production(
        template_member_declarators,
        [template_member_declarators, comma, init_decl],
    );
    g.production(template_member_declarator, [id]);
    g.production(template_member_init_decl, [template_member_declarator]);
    g.production(
        template_member_init_decl,
        [template_member_declarator, eq, assign],
    );
    g.production(
        template_member_init_decl,
        [template_member_declarator, eq, initializer],
    );
    g.production(
        template_member_init_decl,
        [template_member_declarator, eq, macro_string],
    );
    g.production(
        template_member_init_decl,
        [template_member_declarator, parenthesized_initializer],
    );
    g.production(
        template_member_init_decl,
        [template_member_declarator, initializer],
    );
    g.production(declaration, [type_spec, pointers, prototype, semi]);
    g.production(declaration, [type_spec, andand, prototype, semi]);
    g.production(
        declaration,
        [type_spec, declaration_modifier, prototype, semi],
    );
    g.production(
        declaration,
        [type_spec, structured_binding, eq, initializer_clause, semi],
    );
    for binding_initializer in [initializer, parenthesized_initializer] {
        g.production(
            declaration,
            [type_spec, structured_binding, binding_initializer, semi],
        );
    }
    g.production(declaration, [type_spec, semi]);
    g.production(declaration, [type_spec, operator_prototype, semi]);
    g.production(
        declaration,
        [unresolved_return_type, operator_prototype, semi],
    );
    g.production(declaration, [unresolved_return_type, prototype, semi]);
    let unresolved_pointer_return_rule = g.production_id(unresolved_return_type, [id, pointers]);
    g.production(declaration, [id, id, parenthesized_initializer, semi]);
    // The second identifier forces a declaration without guessing a type binding.
    g.production(declaration, [id, unresolved_declarators, semi]);
    g.production(unresolved_declarators, [unresolved_init_decl]);
    g.production(
        unresolved_declarators,
        [unresolved_declarators, comma, init_decl],
    );
    g.production(unresolved_init_decl, [id]);
    g.production(unresolved_init_decl, [id, eq, initializer_clause]);
    g.production(
        unresolved_direct_declaration,
        [id, unresolved_direct_init_decl, semi],
    );
    g.production(unresolved_direct_init_decl, [id, initializer]);
    for prefix in [id, unresolved_array_declarator] {
        g.production(
            unresolved_array_declarator,
            [prefix, lbracket, conditional, rbracket],
        );
        g.production(unresolved_array_declarator, [prefix, lbracket, rbracket]);
    }
    g.production(unresolved_init_decl, [unresolved_array_declarator]);
    g.production(
        unresolved_init_decl,
        [unresolved_array_declarator, eq, initializer_clause],
    );
    let shadowing_declarator_rule = g.production_id(shadowing_declarator, [type_id]);
    g.production(init_decl, [shadowing_declarator]);
    g.production(init_decl, [shadowing_declarator, eq, initializer_clause]);
    g.production(init_decl, [shadowing_declarator, parenthesized_initializer]);
    g.production(
        unresolved_pointer_declaration,
        [id, pointers, id, eq, initializer_clause, semi],
    );
    g.production(
        unresolved_pointer_declaration,
        [k_static, unresolved_pointer_declaration],
    );
    g.production(declaration, [k_extern, declaration]);
    g.production(declaration, [k_inline, declaration]);
    g.production(declaration, [k_constexpr, declaration]);
    g.production(declaration, [k_constexpr, class]);
    g.production(declaration, [k_consteval, declaration]);
    g.production(declaration, [k_constinit, declaration]);
    g.production(declaration, [k_static, declaration]);
    g.production(declaration, [k_friend, declaration]);
    g.production(declaration, [k_virtual, declaration]);
    g.production(declaration, [attribute, declaration]);
    g.production(static_assert, [k_static_assert, lp, assign, rp, semi]);
    for message in [string, concatenated_string] {
        g.production(
            static_assert,
            [k_static_assert, lp, assign, comma, message, rp, semi],
        );
    }
    g.production(attribute, [k_attribute, lp, lp, args, rp, rp]);
    g.production(attribute, [lbracket, lbracket, args, rbracket, rbracket]);
    g.production(attribute, [lbracket, lbracket, rbracket, rbracket]);
    g.production(annotation, [eq, conditional]);
    g.production(
        attribute,
        [lbracket, lbracket, annotation, rbracket, rbracket],
    );
    g.production(declarators, [init_decl]);
    g.production(declarators, [declarators, comma, init_decl]);
    g.production(init_decl, [declarator]);
    g.production(init_decl, [declarator, eq, assign]);
    g.production(init_decl, [declarator, eq, macro_string]);
    g.production(init_decl, [declarator, initializer]);
    g.production(init_decl, [declarator, eq, initializer]);
    g.production(init_decl, [declarator, parenthesized_initializer]);
    let parenthesized_initializer_rule = g.production_id(parenthesized_initializer, [lp, args, rp]);
    let empty_initializer_rule = g.production_id(initializer, [lb, rb]);
    let initializer_rules = [
        empty_initializer_rule,
        g.production_id(initializer, [lb, initializer_values, rb]),
        g.production_id(initializer, [lb, initializer_values, comma, rb]),
    ];
    for (directive, condition) in [(pp_if, expr), (pp_ifdef, pp_id), (pp_ifndef, pp_id)] {
        for first_comma in [false, true] {
            for last_comma in [false, true] {
                let mut parts = vec![
                    lb,
                    directive,
                    condition,
                    directive_newline,
                    initializer_values,
                ];
                parts.extend(first_comma.then_some(comma));
                parts.extend([pp_else, directive_newline, initializer_values]);
                parts.extend(last_comma.then_some(comma));
                parts.extend([pp_endif, directive_newline, rb]);
                let rule = g.production_id(initializer, parts);
                for (token, reduction) in preproc_conditional_rules {
                    if [directive, pp_else, pp_endif].contains(&token) {
                        g.allow_conflict(reduction, rule, directive_newline);
                    }
                }
            }
        }
    }
    for value in [initializer_clause, pack_expansion] {
        g.production(initializer_values, [value]);
        g.production(initializer_values, [initializer_values, comma, value]);
    }
    g.production(
        initializer_values,
        [
            initializer_values,
            comma,
            preproc_conditional,
            directive_newline,
            initializer_clause,
        ],
    );
    g.production(
        initializer,
        [lb, initializer_values, comma, preproc_line, rb],
    );
    let initializer_expression_rule = g.production_id(initializer_clause, [assign]);
    g.production(initializer_clause, [initializer]);
    let macro_string_initializer_rule = g.production_id(initializer_clause, [macro_string]);
    for (lookahead, shift) in preproc_conditional_rules {
        if [pp_else, pp_endif].contains(&lookahead) {
            g.allow_conflict(macro_string_initializer_rule, shift, lookahead);
        }
    }
    g.production(initializer_values, [initializer_pair]);
    g.production(
        initializer_values,
        [initializer_values, comma, initializer_pair],
    );
    g.production(
        initializer_pair,
        [initializer_designator, eq, initializer_clause],
    );
    g.production(initializer_designator, [dot, id]);
    g.production(initializer_designator, [initializer_designator, dot, id]);
    let declarator_identifier_rule = g.production_id(declarator, [id]);
    g.production(
        structured_binding,
        [lbracket, binding_identifiers, rbracket],
    );
    for reference in [amp, andand] {
        g.production(
            structured_binding,
            [reference, lbracket, binding_identifiers, rbracket],
        );
    }
    g.production(binding_identifiers, [id]);
    g.production(binding_identifiers, [binding_identifiers, comma, id]);
    let pointer_declarator_rule = g.production_id(declarator, [pointers, id]);
    let rvalue_declarator_rule = g.production_id(declarator, [andand, id]);
    g.production(declarator, [declarator, lbracket, conditional, rbracket]);
    g.production(declarator, [declarator, lbracket, rbracket]);
    let declarator_function_rule = g.production_id(declarator, [prototype]);
    let grouped_declarator_rule = g.production_id(declarator, [parenthesized_declarator]);
    let pointer_grouped_declarator_rule =
        g.production_id(declarator, [pointers, parenthesized_declarator]);
    g.production(declarator, [qualified_data_declarator]);
    g.production(declarator, [pointers, qualified_data_declarator]);
    let qualified_data_rules = [id, type_id, qualified_type, template_declarator]
        .map(|prefix| g.production_id(qualified_data_declarator, [prefix, scope, id]));
    g.production(parenthesized_declarator, [lp, declarator, rp]);
    let pointer_star_rule = g.production_id(pointers, [star]);
    let pointer_amp_rule = g.production_id(pointers, [amp]);
    let qualified_pointer_star_rule = g.production_id(pointers, [star, pointer_qualifier]);
    g.production(pointer_qualifier, [k_const]);
    let recursive_pointer_star_rule = g.production_id(pointers, [pointers, star]);
    let recursive_pointer_amp_rule = g.production_id(pointers, [pointers, amp]);
    g.production(pointers, [member_pointer]);
    g.production(pointers, [pointers, member_pointer]);
    let member_pointer_rules = [id, type_id, qualified_type]
        .map(|name| g.production_id(member_pointer, [name, scope, star]));
    let empty_parameters_rule = g.production_id(parameters, [lp, rp]);
    g.allow_conflict(rvalue_declarator_rule, empty_parameters_rule, lp);
    let parameters_rule = g.production_id(parameters, [lp, params, rp]);
    g.production(variadic_parameter, [ellipsis]);
    g.production(parameters, [lp, variadic_parameter, rp]);
    g.production(parameters, [lp, params, comma, variadic_parameter, rp]);
    g.production(params, [formal_parameter]);
    g.production(params, [params, comma, formal_parameter]);
    g.production(formal_parameter, [parameter]);
    g.production(formal_parameter, [parameter, default_argument]);
    g.production(default_argument, [eq, initializer_clause]);
    g.production(parameter, [type_spec, declarator]);
    g.production(parameter, [type_spec, declarator, declaration_modifier]);
    g.production(parameter, [attribute, parameter]);
    for parameter_type in [type_spec, unresolved_parameter_type] {
        g.production(parameter, [parameter_type, variadic_declarator]);
    }
    g.production(variadic_declarator, [ellipsis, id]);
    g.production(variadic_declarator, [pointers, ellipsis, id]);
    g.production(variadic_declarator, [pointers, ellipsis]);
    g.production(variadic_declarator, [andand, ellipsis, id]);
    let unnamed_parameter_rule = g.production_id(parameter, [type_spec]);
    let unnamed_pointer_parameter_rule = g.production_id(parameter, [type_spec, pointers]);
    g.production(parameter, [unresolved_parameter_type, pointers]);
    g.production(parameter, [type_spec, andand]);
    let qualified_type_rule = g.production_id(qualified_type, [id, scope, id]);
    let nested_qualified_type_rule = g.production_id(qualified_type, [qualified_type, scope, id]);
    let bound_qualified_type_rule = g.production_id(qualified_type, [id, scope, type_id]);
    let nested_bound_qualified_type_rule =
        g.production_id(qualified_type, [qualified_type, scope, type_id]);
    for rule in class_tag_rules {
        g.allow_conflict(rule, qualified_type_rule, scope);
    }
    g.allow_conflict(enum_name_rules[0], qualified_type_rule, scope);
    g.allow_conflict(enum_name_rules[1], qualified_enum_name_rule, scope);
    g.allow_conflict(qualified_enum_type_rule, nested_qualified_type_rule, scope);
    g.production(parameter, [unresolved_parameter_type, declarator]);
    g.production(parameter, [unresolved_template_member_type, declarator]);
    g.production(parameter, [unresolved_parameter_type]);
    let unresolved_parameter_type_rule = g.production_id(unresolved_parameter_type, [id]);
    let empty_lambda_captures_rule = g.production_id(lambda_captures, []);
    g.production(lambda_captures, [lambda_capture_items]);
    for default in [eq, amp] {
        g.production(lambda_captures, [default]);
        g.production(lambda_captures, [default, comma, lambda_capture_items]);
    }
    g.production(lambda_capture_items, [lambda_capture]);
    g.production(
        lambda_capture_items,
        [lambda_capture_items, comma, lambda_capture],
    );
    g.production(lambda_capture, [id]);
    g.production(lambda_capture, [amp, id]);
    g.production(lambda_capture, [k_this]);
    g.production(optional_lambda_parameters, []);
    g.production(optional_lambda_parameters, [parameters]);
    g.production(
        lambda,
        [
            lbracket,
            lambda_captures,
            rbracket,
            optional_lambda_parameters,
            body,
        ],
    );
    let template_declarator_rule =
        g.production_id(template_declarator, [id, lt, template_type_arguments, gt]);
    let bound_template_declarator_rule = g.production_id(
        template_declarator,
        [type_id, lt, template_type_arguments, gt],
    );
    let mut nonvirtual_prototype_rules = Vec::new();
    for name in [
        id,
        template_declarator,
        parenthesized_declarator,
        shadowing_declarator,
    ] {
        nonvirtual_prototype_rules.extend([
            g.production_id(prototype, [name, parameters]),
            g.production_id(prototype, [name, parameters, trailing_return]),
            g.production_id(prototype, [name, parameters, function_qualifiers]),
            g.production_id(
                prototype,
                [name, parameters, function_qualifiers, trailing_return],
            ),
        ]);
        g.production(prototype, [name, parameters, virtual_specifiers]);
        g.production(
            prototype,
            [name, parameters, function_qualifiers, virtual_specifiers],
        );
        g.production(
            prototype,
            [name, parameters, trailing_return, virtual_specifiers],
        );
        g.production(
            prototype,
            [
                name,
                parameters,
                function_qualifiers,
                trailing_return,
                virtual_specifiers,
            ],
        );
    }
    let prototype_scope_rule = g.production_id(prototype, [id, scope, prototype]);
    let bound_prototype_scope_rule = g.production_id(prototype, [type_id, scope, prototype]);
    g.production(prototype, [template_declarator, scope, prototype]);
    for name in [id, type_id, template_declarator] {
        g.production(operator_prototype, [name, scope, operator_prototype]);
    }
    let mut nonvirtual_operator_rules = vec![
        g.production_id(operator_prototype, [k_operator, operator_name, parameters]),
        g.production_id(
            operator_prototype,
            [k_operator, operator_name, parameters, trailing_return],
        ),
        g.production_id(
            operator_prototype,
            [k_operator, operator_name, parameters, function_qualifiers],
        ),
        g.production_id(
            operator_prototype,
            [
                k_operator,
                operator_name,
                parameters,
                function_qualifiers,
                trailing_return,
            ],
        ),
    ];
    g.production(literal_operator_id, [k_operator, user_defined_string]);
    g.production(literal_operator_id, [k_operator, string, id]);
    for tail in [
        vec![parameters],
        vec![parameters, trailing_return],
        vec![parameters, function_qualifiers],
        vec![parameters, function_qualifiers, trailing_return],
    ] {
        nonvirtual_operator_rules.push(g.production_id(
            operator_prototype,
            std::iter::once(literal_operator_id).chain(tail),
        ));
    }
    g.production(function_qualifiers, [k_const]);
    g.production(function_qualifiers, [noexcept_specifier]);
    g.production(function_qualifiers, [k_const, noexcept_specifier]);
    for reference in [amp, andand] {
        g.production(function_qualifiers, [reference]);
        g.production(function_qualifiers, [k_const, reference]);
        g.production(function_qualifiers, [reference, noexcept_specifier]);
        g.production(
            function_qualifiers,
            [k_const, reference, noexcept_specifier],
        );
    }
    g.production(function_qualifiers, [function_attribute_macro]);
    g.production(
        function_qualifiers,
        [function_qualifiers, function_attribute_macro],
    );
    // Raw names keep override and final on their explicit qualifier paths.
    let plain_function_attribute_rule = g.production_id(function_attribute_macro, [raw_id]);
    for lookahead in identifier_tokens.into_iter().chain([type_id, scope]) {
        g.allow_conflict(
            identifier_rules[0],
            plain_function_attribute_rule,
            lookahead,
        );
    }
    let empty_function_attribute_rule = g.production_id(function_attribute_macro, [raw_id, lp, rp]);
    g.allow_conflict(identifier_rules[0], empty_function_attribute_rule, lp);
    g.allow_conflict(
        plain_function_attribute_rule,
        empty_function_attribute_rule,
        lp,
    );
    let argument_function_attribute_rules = [args, structured_macro_args]
        .map(|arguments| g.production_id(function_attribute_macro, [raw_id, lp, arguments, rp]));
    let override_final_rule = g.production_id(virtual_specifiers, [k_override, k_final]);
    let final_override_rule = g.production_id(virtual_specifiers, [k_final, k_override]);
    // Keep existing qualifier paths ahead of unresolved macro bodies.
    for reduction in nonvirtual_prototype_rules
        .iter()
        .chain(&nonvirtual_operator_rules)
        .chain(&nonvirtual_conversion_rules)
        .copied()
    {
        for shift in [
            plain_function_attribute_rule,
            empty_function_attribute_rule,
            argument_function_attribute_rules[0],
            argument_function_attribute_rules[1],
        ] {
            g.commit_shift(reduction, shift, raw_id);
        }
    }
    for reduction in nonvirtual_prototype_rules
        .iter()
        .chain(&nonvirtual_conversion_rules)
        .copied()
    {
        for (lookahead, shifts) in [
            (k_override, [override_specifier_rule, override_final_rule]),
            (k_final, [final_specifier_rule, final_override_rule]),
        ] {
            for shift in shifts {
                g.commit_shift(reduction, shift, lookahead);
            }
        }
    }
    g.commit_shift(override_specifier_rule, override_final_rule, k_final);
    g.commit_shift(final_specifier_rule, final_override_rule, k_override);
    g.allow_conflict(identifier_rules[3], final_specifier_rule, lb);
    g.allow_conflict(identifier_rules[4], override_specifier_rule, lb);
    let noexcept_rule = g.production_id(noexcept_specifier, [k_noexcept]);
    let noexcept_expression_rule = g.production_id(noexcept_specifier, [k_noexcept, lp, expr, rp]);
    g.production(trailing_return, [arrow, type_descriptor]);
    let deleted_function_rule = g.production_id(special_function_body, [eq, k_delete, semi]);
    let defaulted_function_rule = g.production_id(special_function_body, [eq, k_default, semi]);
    g.production(special_function_body, [macro_definition]);
    for function_body in [body, try_stmt, special_function_body] {
        g.production(function, [type_spec, prototype, function_body]);
        g.production(function, [unresolved_return_type, prototype, function_body]);
        g.production(function, [type_spec, pointers, prototype, function_body]);
        g.production(function, [type_spec, andand, prototype, function_body]);
        g.production(
            operator_function,
            [type_spec, operator_prototype, function_body],
        );
        g.production(
            operator_function,
            [type_spec, pointers, operator_prototype, function_body],
        );
        g.production(
            operator_function,
            [unresolved_return_type, operator_prototype, function_body],
        );
    }
    g.production(function, [attribute, function]);
    g.production(function, [k_inline, function]);
    g.production(function, [k_inline, declaration_modifier, function]);
    g.production(function, [k_static, function]);
    g.production(function, [k_virtual, function]);
    g.production(function, [k_constexpr, function]);
    g.production(function, [k_constexpr, declaration_modifier, function]);
    g.production(function, [k_consteval, function]);
    g.production(function, [k_friend, function]);
    g.production(operator_function, [k_friend, operator_function]);
    g.production(operator_function, [k_inline, operator_function]);
    g.production(operator_function, [k_constexpr, operator_function]);
    for name in [id, type_id] {
        g.production(constructor_declaration, [name, parameters, semi]);
        g.production(
            constructor_declaration,
            [name, parameters, noexcept_specifier, semi],
        );
        g.production(destructor_declaration, [tilde, name, parameters, semi]);
        g.production(
            destructor_declaration,
            [tilde, name, parameters, noexcept_specifier, semi],
        );
        for tail in [semi, body, special_function_body] {
            let node = if tail == semi {
                destructor_declaration
            } else {
                destructor
            };
            g.production(node, [tilde, name, parameters, virtual_specifiers, tail]);
            g.production(
                node,
                [
                    tilde,
                    name,
                    parameters,
                    noexcept_specifier,
                    virtual_specifiers,
                    tail,
                ],
            );
        }
        g.production(constructor, [name, parameters, special_function_body]);
        g.production(
            constructor,
            [name, parameters, noexcept_specifier, special_function_body],
        );
        g.production(destructor, [tilde, name, parameters, special_function_body]);
        g.production(
            destructor,
            [
                tilde,
                name,
                parameters,
                noexcept_specifier,
                special_function_body,
            ],
        );
        g.production(constructor, [name, parameters, body]);
        g.production(
            constructor,
            [name, parameters, constructor_initializers, body],
        );
        g.production(constructor, [name, parameters, noexcept_specifier, body]);
        g.production(
            constructor,
            [
                name,
                parameters,
                noexcept_specifier,
                constructor_initializers,
                body,
            ],
        );
        g.production(destructor, [tilde, name, parameters, body]);
        g.production(
            destructor,
            [tilde, name, parameters, noexcept_specifier, body],
        );
    }
    let qualified_special_function_rules =
        [id, type_id, qualified_type, template_type].map(|prefix| {
            [
                g.production_id(qualified_constructor, [prefix, scope, constructor]),
                g.production_id(qualified_destructor, [prefix, scope, destructor]),
            ]
        });
    g.production(constructor, [attribute, constructor]);
    g.production(constructor, [k_explicit, constructor]);
    g.production(constructor, [k_explicit, declaration_modifier, constructor]);
    g.production(constructor, [k_constexpr, constructor]);
    g.production(constructor, [k_inline, constructor]);
    g.production(constructor_declaration, [k_inline, constructor_declaration]);
    g.production(destructor, [k_virtual, destructor]);
    g.production(destructor_declaration, [k_virtual, destructor_declaration]);
    g.production(
        constructor_declaration,
        [k_explicit, constructor_declaration],
    );
    g.production(
        constructor_declaration,
        [k_constexpr, constructor_declaration],
    );
    g.production(constructor_initializers, [colon, member_initializer]);
    g.production(constructor_initializers, [colon, constructor_initializer]);
    g.production(
        constructor_initializers,
        [constructor_initializers, comma, member_initializer],
    );
    g.production(
        constructor_initializers,
        [constructor_initializers, comma, constructor_initializer],
    );
    g.production(
        constructor_initializers,
        [constructor_initializers, preproc_line],
    );
    g.production(constructor_initializer, [preproc_line, member_initializer]);
    g.production(
        constructor_initializer,
        [preproc_line, constructor_initializer],
    );
    g.production(member_initializer, [macro_call, member_initializer]);
    g.production(member_initializer, [id, parenthesized_initializer]);
    g.production(member_initializer, [type_id, parenthesized_initializer]);
    g.production(
        member_initializer,
        [template_type, parenthesized_initializer],
    );
    g.production(
        member_initializer,
        [qualified_type, parenthesized_initializer],
    );
    for name in [id, type_id, template_type, qualified_type] {
        g.production(member_initializer, [name, lp, rp]);
        g.production(member_initializer, [name, initializer]);
    }
    for op in [
        plus, minus, star, slash, percent, eq, eqeq, neq, lt, gt, lte, gte, spaceship, shl, shr,
        amp, pipe, caret, bang, tilde, inc, dec, plus_eq, minus_eq, mul_eq, div_eq, andand, oror,
        arrow, arrow_star, comma, k_co_await,
    ]
    .into_iter()
    .chain(replacement_operators[..6].iter().copied())
    {
        let rule = g.production_id(operator_name, [op]);
        if op == comma {
            g.allow_conflict(operator_macro_argument_rule.unwrap(), rule, comma);
        }
    }
    g.production(operator_name, [lp, rp]);
    g.production(operator_name, [lbracket, rbracket]);
    for keyword in [k_new, k_delete] {
        let scalar_rule = g.production_id(operator_name, [keyword]);
        let array_rule = g.production_id(operator_name, [keyword, lbracket, rbracket]);
        g.allow_conflict(scalar_rule, array_rule, lbracket);
    }
    let body_rule = g.production_id(body, [lb, statements, rb]);
    let empty_statements_rule = g.production_id(statements, []);
    g.production(statements, [statement_sequence]);
    g.production(statement_sequence, [statement]);
    g.production(statement_sequence, [statement_sequence, statement]);
    g.production(statement, [matched_statement]);
    g.production(statement, [unmatched_statement]);
    g.production(matched_statement, [non_control_statement]);
    g.production(matched_statement, [if_stmt]);
    g.production(matched_statement, [while_stmt]);
    g.production(matched_statement, [for_stmt]);
    g.production(matched_statement, [switch_stmt]);
    g.production(unmatched_statement, [unmatched_if]);
    g.production(unmatched_statement, [unmatched_while]);
    g.production(unmatched_statement, [unmatched_for]);
    g.production(matched_statement, [labeled_statement]);
    g.production(unmatched_statement, [unmatched_labeled_statement]);
    for name in [id, type_id] {
        g.production(labeled_statement, [name, colon, matched_statement]);
        g.production(
            unmatched_labeled_statement,
            [name, colon, unmatched_statement],
        );
        g.production(goto_stmt, [k_goto, name, semi]);
    }
    let body_statement_rule = g.production_id(non_control_statement, [body]);
    g.production(non_control_statement, [macro_statement]);
    g.production(non_control_statement, [class]);
    g.production(non_control_statement, [declaration]);
    g.production(non_control_statement, [macro_declaration]);
    let statement_macro_prefix_rule = g.production_id(statement_macro_prefix, [id, lp, id, id, rp]);
    let string_statement_macro_prefix_rule =
        g.production_id(statement_macro_prefix, [id, lp, id, id, string, rp]);
    g.allow_conflict(unresolved_return_rule, statement_macro_prefix_rule, lp);
    g.allow_conflict(
        word_macro_arguments_rule,
        string_statement_macro_prefix_rule,
        rp,
    );
    // Word-only macro prefixes require a declaration, not a following body.
    for target in [declaration, macro_declaration] {
        g.production(macro_declaration, [statement_macro_prefix, target]);
    }
    g.production(
        macro_declaration,
        [k_const, declaration_modifier, primitive, declarators, semi],
    );
    for specifier in [primitive, k_auto, id, type_id] {
        g.production(
            macro_declaration,
            [declaration_modifier, specifier, declarators, semi],
        );
    }
    g.production(non_control_statement, [unresolved_pointer_declaration]);
    g.production(non_control_statement, [alias]);
    g.production(non_control_statement, [type_definition]);
    g.production(non_control_statement, [using_decl]);
    g.production(non_control_statement, [static_assert]);
    g.production(non_control_statement, [expr_stmt]);
    g.production(non_control_statement, [return_stmt]);
    g.production(non_control_statement, [goto_stmt]);
    g.production(non_control_statement, [co_return_stmt]);
    g.production(non_control_statement, [do_stmt]);
    g.production(non_control_statement, [throw_stmt]);
    g.production(non_control_statement, [try_stmt]);
    g.production(non_control_statement, [preproc_line]);
    g.production(non_control_statement, [k_break, semi]);
    g.production(non_control_statement, [k_continue, semi]);
    g.production(expr_stmt, [expr, semi]);
    g.production(expr_stmt, [semi]);
    g.production(return_stmt, [k_return, semi]);
    g.production(return_stmt, [k_return, expr, semi]);
    g.production(return_stmt, [k_return, initializer, semi]);
    g.production(co_return_stmt, [k_co_return, semi]);
    g.production(co_return_stmt, [k_co_return, expr, semi]);
    g.production(co_return_stmt, [k_co_return, initializer, semi]);
    g.production(coroutine_stmt, [co_await_expr, semi]);
    g.production(coroutine_stmt, [co_yield_expr, semi]);
    g.production(do_stmt, [k_do, statement, k_while, lp, expr, rp, semi]);
    g.production(throw_stmt, [k_throw, expr, semi]);
    g.production(throw_stmt, [k_throw, semi]);
    g.production(try_stmt, [k_try, body, catch_handlers]);
    g.production(catch_handlers, [catch_clause]);
    g.production(catch_handlers, [catch_handlers, catch_clause]);
    g.production(catch_clause, [k_catch, lp, ellipsis, rp, body]);
    g.production(catch_clause, [k_catch, lp, parameter, rp, body]);
    g.production(condition, [expr]);
    g.production(condition, [condition_declaration]);
    g.production(
        condition_declaration,
        [type_spec, declarator, eq, initializer_clause],
    );
    g.production(condition_declaration, [type_spec, declarator, initializer]);
    g.production(if_prefix, [k_if]);
    g.production(if_prefix, [k_if, k_constexpr]);
    g.production(if_prefix, [k_if, conditional_modifier]);
    g.production(conditional_modifier, [id]);
    // Keep this prefix limited to the original closing-directive form.
    let preprocessor_else_directive_rule =
        g.production_id(preprocessor_else_directive, [pp_endif, directive_newline]);
    g.allow_conflict(
        body_statement_rule,
        preprocessor_else_directive_rule,
        pp_endif,
    );
    g.production(preprocessor_else, [preprocessor_else_directive, k_else]);
    g.production(
        preprocessor_else,
        [preprocessor_else_directive, preprocessor_else],
    );
    g.production(
        if_stmt,
        [
            if_prefix,
            lp,
            condition,
            rp,
            matched_statement,
            k_else,
            matched_statement,
        ],
    );
    g.production(unmatched_if, [if_prefix, lp, condition, rp, statement]);
    g.production(
        if_stmt,
        [if_prefix, lp, condition, rp, body, preprocessor_else, body],
    );
    g.production(
        unmatched_if,
        [
            if_prefix,
            lp,
            condition,
            rp,
            matched_statement,
            k_else,
            unmatched_statement,
        ],
    );
    g.production(while_stmt, [k_while, lp, condition, rp, matched_statement]);
    g.production(
        unmatched_while,
        [k_while, lp, condition, rp, unmatched_statement],
    );
    g.production(
        for_stmt,
        [
            k_for,
            lp,
            for_initializer,
            opt_expr,
            semi,
            opt_expr,
            rp,
            matched_statement,
        ],
    );
    g.production(for_initializer, [declaration]);
    g.production(for_initializer, [bound_member_declaration]);
    g.production(for_initializer, [unresolved_pointer_declaration]);
    g.production(for_initializer, [opt_expr, semi]);
    g.production(
        unmatched_for,
        [
            k_for,
            lp,
            for_initializer,
            opt_expr,
            semi,
            opt_expr,
            rp,
            unmatched_statement,
        ],
    );
    for binding in [declarator, structured_binding] {
        g.production(range_declaration, [type_spec, binding]);
    }
    g.production(
        for_stmt,
        [
            k_for,
            lp,
            range_declaration,
            colon,
            expr,
            rp,
            matched_statement,
        ],
    );
    g.production(
        unmatched_for,
        [
            k_for,
            lp,
            range_declaration,
            colon,
            expr,
            rp,
            unmatched_statement,
        ],
    );
    g.production(
        switch_stmt,
        [k_switch, lp, condition, rp, lb, switch_sections, rb],
    );
    g.production(switch_sections, []);
    g.production(switch_sections, [switch_sections, switch_section]);
    g.production(switch_section, [k_case, expr, colon, statements]);
    g.production(switch_section, [k_default, colon, statements]);
    g.production(opt_expr, []);
    g.production(opt_expr, [expr]);

    g.production(expr, [comma_expr]);
    let comma_assignment_rule = g.production_id(comma_expr, [assign]);
    let recursive_comma_rule = g.production_id(comma_expr, [comma_expr, comma, assign]);
    g.production(assign, [conditional]);
    g.production(assign, [co_yield_expr]);
    g.production(assign, [throw_expr]);
    let throw_expression_rule = g.production_id(throw_expr, [k_throw, assign]);
    for lookahead in [semi, comma] {
        g.allow_conflict(throw_expression_rule, comma_assignment_rule, lookahead);
    }
    g.production(co_yield_expr, [k_co_yield, assign]);
    g.production(co_yield_expr, [k_co_yield, initializer]);
    for oper in [eq, plus_eq, minus_eq, mul_eq, div_eq]
        .into_iter()
        .chain(replacement_operators[..6].iter().copied())
    {
        g.production(assign, [unary, oper, initializer_clause]);
    }
    g.production(conditional, [logical_or]);
    g.production(
        conditional,
        [logical_or, question, expr, colon, conditional],
    );
    g.production(logical_or, [logical_and]);
    g.production(logical_or, [logical_or, oror, logical_and]);
    g.production(logical_and, [bitwise_or]);
    g.production(logical_and, [logical_and, andand, bitwise_or]);
    g.production(bitwise_or, [bitwise_xor]);
    g.production(bitwise_or, [bitwise_or, pipe, bitwise_xor]);
    g.production(bitwise_xor, [bitwise_and]);
    g.production(bitwise_xor, [bitwise_xor, caret, bitwise_and]);
    g.production(bitwise_and, [equality]);
    g.production(bitwise_and, [bitwise_and, amp, equality]);
    g.production(equality, [relational]);
    for oper in [eqeq, neq] {
        g.production(equality, [equality, oper, relational]);
    }
    g.production(relational, [comparison]);
    let relational_lt_rule = g.production_id(relational, [relational, lt, comparison]);
    for oper in [gt, lte, gte] {
        g.production(relational, [relational, oper, comparison]);
    }
    g.production(comparison, [shift]);
    g.production(comparison, [comparison, spaceship, shift]);
    g.production(shift, [additive]);
    for oper in [shl, shr] {
        g.production(shift, [shift, oper, additive]);
    }
    g.production(additive, [multiplicative]);
    for oper in [plus, minus] {
        g.production(additive, [additive, oper, multiplicative]);
    }
    let pointer_to_member_unary_rule = g.production_id(pointer_to_member, [unary]);
    for oper in [dot_star, arrow_star] {
        g.production(pointer_to_member, [pointer_to_member, oper, unary]);
    }
    g.production(multiplicative, [pointer_to_member]);
    for oper in [star, slash, percent] {
        g.production(multiplicative, [multiplicative, oper, pointer_to_member]);
    }
    // Template delimiters exclude unparenthesized greater-than and right-shift operators.
    let mut template_operand = additive;
    for (name, operators) in [
        ("template_shift_expression", vec![shl]),
        ("template_comparison_expression", vec![spaceship]),
        ("template_relational_expression", vec![lt, lte, gte]),
        ("template_equality_expression", vec![eqeq, neq]),
        ("template_bitwise_and_expression", vec![amp]),
        ("template_bitwise_xor_expression", vec![caret]),
        ("template_bitwise_or_expression", vec![pipe]),
        ("template_logical_and_expression", vec![andand]),
        ("template_logical_or_expression", vec![oror]),
    ] {
        let level = g.nonterminal(name, true);
        g.production(level, [template_operand]);
        for operator in operators {
            g.production(level, [level, operator, template_operand]);
        }
        template_operand = level;
    }
    g.production(template_value_expr, [template_operand]);
    g.production(
        template_value_expr,
        [
            template_operand,
            question,
            template_value_expr,
            colon,
            template_value_expr,
        ],
    );
    g.production(unary, [postfix]);
    g.production(unary, [co_await_expr]);
    g.production(co_await_expr, [k_co_await, unary]);
    g.production(unary, [reflection_expr]);
    for name in [id, type_id] {
        g.production(reflection_expr, [reflection_operator, name]);
    }
    g.production(unary, [c_style_cast]);
    let c_style_cast_rules = [primitive, type_id].map(|cast_type| {
        let rule = g.production_id(c_style_cast, [lp, cast_type, rp, unary]);
        g.production(c_style_cast, [lp, cast_type, pointers, rp, unary]);
        g.production(construction, [lp, cast_type, rp, initializer]);
        rule
    });
    g.production(unary, [sizeof_expr]);
    g.production(unary, [new_expr]);
    g.production(unary, [delete_expr]);
    g.production(new_prefix, [k_new]);
    g.production(new_prefix, [scope, k_new]);
    let new_type_rules = [type_spec, id].map(|base| {
        let plain = g.production_id(new_type, [base]);
        let pointer = g.production_id(new_type, [base, pointers]);
        g.production(new_type, [base, new_array]);
        g.production(new_type, [base, pointers, new_array]);
        [plain, pointer]
    });
    let new_array_rule = g.production_id(new_array, [lbracket, opt_expr, rbracket]);
    g.production(new_array, [new_array, lbracket, conditional, rbracket]);
    g.production(optional_new_initializer, []);
    g.production(optional_new_initializer, [new_initializer]);
    g.production(new_initializer, [lp, rp]);
    g.production(new_initializer, [parenthesized_initializer]);
    g.production(new_initializer, [initializer]);
    g.production(new_expr, [new_prefix, new_type, optional_new_initializer]);
    g.production(
        new_expr,
        [
            new_prefix,
            parenthesized_initializer,
            new_type,
            optional_new_initializer,
        ],
    );
    g.production(
        new_expr,
        [new_prefix, lp, new_type, rp, optional_new_initializer],
    );
    g.production(
        new_expr,
        [
            new_prefix,
            parenthesized_initializer,
            lp,
            new_type,
            rp,
            optional_new_initializer,
        ],
    );
    g.production(delete_expr, [k_delete, unary]);
    g.production(delete_expr, [scope, k_delete, unary]);
    let delete_array_rules = [
        g.production_id(delete_expr, [k_delete, lbracket, rbracket, unary]),
        g.production_id(delete_expr, [scope, k_delete, lbracket, rbracket, unary]),
    ];
    g.production(unary, [defined_expr]);
    g.production(defined_expr, [pp_defined, pp_id]);
    g.production(defined_expr, [pp_defined, lp, pp_id, rp]);
    g.production(sizeof_expr, [k_sizeof, lp, type_spec, rp]);
    g.production(sizeof_expr, [k_sizeof, unary]);
    for name in [id, type_id] {
        g.production(sizeof_expr, [k_sizeof, ellipsis, lp, name, rp]);
    }
    for oper in [plus, minus, bang, tilde, star, amp, inc, dec] {
        g.production(unary, [oper, unary]);
    }
    g.production(postfix, [primary]);
    g.production(postfix, [call]);
    g.production(postfix, [construction]);
    g.production(postfix, [value_init]);
    g.production(postfix, [named_cast]);
    g.production(construction, [id, initializer]);
    g.production(construction, [type_spec, initializer]);
    g.production(construction, [type_id, parenthesized_initializer]);
    g.production(
        construction,
        [
            type_id,
            lt,
            template_type_arguments,
            gt,
            parenthesized_initializer,
        ],
    );
    g.production(construction, [type_id, lt, gt, parenthesized_initializer]);
    g.production(
        construction,
        [id, scope, type_id, parenthesized_initializer],
    );
    g.production(construction, [scope, type_id, parenthesized_initializer]);
    g.allow_conflict(
        bound_qualified_type_rule,
        parenthesized_initializer_rule,
        lp,
    );
    for cast in [
        k_static_cast,
        k_dynamic_cast,
        k_const_cast,
        k_reinterpret_cast,
    ] {
        g.production(named_cast, [cast, lt, type_descriptor, gt, lp, expr, rp]);
    }
    let postfix_field_rule = g.production_id(postfix, [field]);
    g.production(postfix, [subscript]);
    g.production(postfix, [update]);
    g.production(call, [postfix, lp, rp]);
    g.production(call, [postfix, lp, args, rp]);
    g.production(call, [postfix, lp, header_name, rp]);
    g.production(template_type_argument, [type_spec]);
    g.production(template_type_argument, [type_spec, pointers]);
    g.production(template_type_argument, [type_spec, andand]);
    g.production(
        template_type_argument,
        [type_spec, lp, pointers, rp, parameters],
    );
    g.production(template_type_argument, [type_spec, lp, pointers, rp]);
    g.production(
        template_type_argument,
        [type_spec, lp, pointers, rp, lbracket, conditional, rbracket],
    );
    g.production(template_type_argument, [id, pointers]);
    let unresolved_rvalue_argument_rule = g.production_id(template_type_argument, [id, andand]);
    g.production(
        template_type_argument,
        [unresolved_type, lbracket, conditional, rbracket],
    );
    g.production(
        template_type_argument,
        [type_id, lbracket, conditional, rbracket],
    );
    g.production(
        template_type_argument,
        [primitive, lbracket, conditional, rbracket],
    );
    g.production(
        template_type_argument,
        [k_const, primitive, lbracket, conditional, rbracket],
    );
    g.production(value_template_argument, [template_value_expr]);
    g.production(template_pack_expansion, [type_spec, ellipsis]);
    g.production(template_pack_expansion, [template_value_expr, ellipsis]);
    for argument in [
        template_type_argument,
        value_template_argument,
        template_pack_expansion,
    ] {
        g.production(template_type_arguments, [argument]);
        g.production(
            template_type_arguments,
            [template_type_arguments, comma, argument],
        );
    }
    let template_id_rule = g.production_id(template_id, [id, lt, template_type_arguments, gt]);
    let empty_template_id_rule = g.production_id(template_id, [id, lt, gt]);
    g.production(
        template_id,
        [k_operator, operator_name, lt, template_type_arguments, gt],
    );
    let field_scope_rule = g.production_id(field, [postfix, scope, id]);
    let bound_field_scope_rule = g.production_id(field, [type_id, scope, id]);
    let bound_template_field_rules = [
        g.production_id(field, [type_id, lt, template_type_arguments, gt, scope, id]),
        g.production_id(field, [type_id, lt, gt, scope, id]),
    ];
    let global_field_rule = g.production_id(field, [scope, id]);
    let global_type_rule = g.production_id(qualified_type, [scope, id]);
    let qualified_template_rule =
        g.production_id(template_id, [field, lt, template_type_arguments, gt]);
    let empty_qualified_template_rule = g.production_id(template_id, [field, lt, gt]);
    g.production(postfix, [template_id]);
    g.production(pack_expansion, [assign, ellipsis]);
    for argument in [initializer_clause, pack_expansion] {
        g.production(args, [argument]);
        g.production(args, [args, comma, argument]);
    }
    g.production(statement_argument, [body]);
    g.production(args, [statement_argument]);
    g.production(args, [args, comma, statement_argument]);
    g.production(field, [postfix, dot, id]);
    g.production(field, [postfix, arrow, id]);
    for access in [dot, arrow] {
        g.production(field, [postfix, access, type_id]);
        g.production(field, [postfix, access, k_template, id]);
        g.production(field, [postfix, access, k_operator, operator_name]);
    }
    let decltype_field_rule = g.production_id(field, [decltype_specifier, scope, id]);
    g.allow_conflict(decltype_type_spec_rule, decltype_field_rule, scope);
    g.production(field, [postfix, scope, pp_id]);
    g.production(subscript, [postfix, lbracket, expr, rbracket]);
    g.production(update, [postfix, inc]);
    g.production(update, [postfix, dec]);
    let primary_identifier_rule = g.production_id(primary, [id]);
    for base_rule in unresolved_base_argument_rules {
        for lookahead in [comma, gt] {
            g.allow_conflict(base_rule, primary_identifier_rule, lookahead);
        }
    }
    g.allow_conflict(
        primary_identifier_rule,
        unresolved_rvalue_argument_rule,
        andand,
    );
    g.production(primary, [pp_id]);
    g.production(primary, [pp_number]);
    g.production(primary, [number]);
    g.production(primary, [string]);
    g.production(primary, [char_lit]);
    g.production(primary, [encoded_string]);
    g.production(primary, [encoded_char]);
    g.production(primary, [user_defined_string]);
    for first in [string, encoded_string] {
        for second in [string, encoded_string] {
            g.production(concatenated_string, [first, second]);
        }
        g.production(concatenated_string, [concatenated_string, first]);
    }
    g.production(primary, [concatenated_string]);
    g.production(macro_string, [raw_id, string]);
    for first in [string, encoded_string, concatenated_string] {
        for second in [string, encoded_string, concatenated_string] {
            g.production(macro_string, [first, id, second]);
        }
        g.production(macro_string, [macro_string, id, first]);
        g.production(macro_string, [macro_string, preproc_line, first]);
    }
    g.production(macro_string, [macro_string, preproc_line]);
    g.production(primary, [k_true]);
    g.production(primary, [k_false]);
    g.production(primary, [null_pointer]);
    g.production(primary, [k_this]);
    g.production(primary, [lambda]);
    g.production(primary, [fold]);
    for operator in [plus, andand, oror] {
        g.production(fold, [lp, ellipsis, operator, unary, rp]);
        let unary_right_fold_rule = g.production_id(fold, [lp, unary, operator, ellipsis, rp]);
        g.allow_conflict(
            pointer_to_member_unary_rule,
            unary_right_fold_rule,
            operator,
        );
        g.production(fold, [lp, unary, operator, ellipsis, operator, unary, rp]);
    }
    g.production(primary, [lp, expr, rp]);

    for initializer_rule in initializer_rules {
        g.allow_conflict(macro_identifier_rule, initializer_rule, lb);
    }
    for macro_rule in [
        macro_arguments_rule,
        empty_macro_arguments_rule,
        variadic_macro_arguments_rule,
        structured_macro_call_rule,
    ] {
        g.allow_conflict(primary_identifier_rule, macro_rule, lp);
    }
    g.allow_conflict(empty_statements_rule, empty_initializer_rule, rb);
    // Identifier alternatives now own the terminal shifts in these conflicts.
    for (lookahead, shift) in identifier_tokens.into_iter().zip(identifier_rules) {
        for reduction in [
            unresolved_return_rule,
            unresolved_pointer_return_rule,
            unresolved_member_type_rule,
            macro_identifier_rule,
            declaration_modifier_rule,
            known_type_rule,
            primitive_type_rule,
        ] {
            g.allow_conflict(reduction, shift, lookahead);
        }
    }
    // Identifiers can start a type suffix or an unresolved macro body.
    for (lookahead, shift) in identifier_tokens.into_iter().zip(identifier_rules) {
        for reduction in type_descriptor_rules {
            g.allow_conflict(reduction, shift, lookahead);
        }
    }
    g.allow_conflict(initializer_expression_rule, comma_assignment_rule, comma);
    g.allow_conflict(initializer_expression_rule, recursive_comma_rule, comma);
    for delete_array_rule in delete_array_rules {
        g.allow_conflict(empty_lambda_captures_rule, delete_array_rule, rbracket);
    }
    for rules in new_type_rules {
        g.commit_shift(rules[0], pointer_star_rule, star);
        g.commit_shift(rules[0], qualified_pointer_star_rule, star);
        g.commit_shift(rules[0], pointer_amp_rule, amp);
        g.commit_shift(rules[1], recursive_pointer_star_rule, star);
        g.commit_shift(rules[1], recursive_pointer_amp_rule, amp);
    }
    g.allow_conflict(new_type_rules[1][0], template_type_rule, lt);
    g.allow_conflict(new_type_rules[1][0], empty_template_type_rule, lt);
    g.allow_conflict(new_type_rules[1][0], qualified_type_rule, scope);
    g.allow_conflict(new_type_rules[1][0], primary_identifier_rule, rp);
    g.allow_conflict(primary_identifier_rule, new_array_rule, lbracket);
    g.allow_conflict(known_type_rule, bound_template_type_rule, lt);
    g.allow_conflict(known_type_rule, empty_bound_template_type_rule, lt);
    g.allow_conflict(bound_template_type_rule, bound_template_value_init_rule, lp);
    g.allow_conflict(
        empty_bound_template_type_rule,
        empty_bound_template_value_init_rule,
        lp,
    );
    g.allow_conflict(qualified_type_spec_rule, qualified_template_type_rule, lt);
    g.allow_conflict(
        qualified_type_spec_rule,
        empty_qualified_template_type_rule,
        lt,
    );
    g.allow_conflict(unresolved_const_type_rule, template_type_rule, lt);
    g.allow_conflict(unresolved_const_type_rule, empty_template_type_rule, lt);
    g.allow_conflict(unresolved_const_type_rule, qualified_type_rule, scope);
    g.allow_conflict(enum_base_rules[1], template_type_rule, lt);
    g.allow_conflict(enum_base_rules[1], empty_template_type_rule, lt);
    g.allow_conflict(enum_base_rules[1], qualified_type_rule, scope);
    for reduction in [
        unresolved_return_rule,
        unresolved_pointer_return_rule,
        unresolved_member_type_rule,
        macro_identifier_rule,
        declaration_modifier_rule,
        known_type_rule,
        primitive_type_rule,
    ] {
        g.allow_conflict(reduction, member_pointer_rules[1], type_id);
        g.allow_conflict(reduction, shadowing_declarator_rule, type_id);
    }
    for lookahead in identifier_tokens.into_iter().chain([type_id]) {
        g.allow_conflict(
            unresolved_member_type_rule,
            unresolved_return_rule,
            lookahead,
        );
        g.allow_conflict(macro_identifier_rule, unresolved_return_rule, lookahead);
        g.allow_conflict(declaration_modifier_rule, unresolved_return_rule, lookahead);
        g.allow_conflict(macro_identifier_rule, declaration_modifier_rule, lookahead);
        g.allow_conflict(
            unresolved_member_type_rule,
            declaration_modifier_rule,
            lookahead,
        );
    }
    g.allow_conflict(unresolved_return_rule, macro_arguments_rule, lp);
    g.allow_conflict(unresolved_return_rule, structured_macro_call_rule, lp);
    g.allow_conflict(unresolved_return_rule, empty_parameters_rule, lp);
    g.allow_conflict(unresolved_member_type_rule, empty_parameters_rule, lp);
    g.allow_conflict(unresolved_member_type_rule, unresolved_return_rule, lp);
    g.allow_conflict(unresolved_return_rule, primary_identifier_rule, lp);
    for rule in macro_template_parameter_rules {
        g.allow_conflict(unresolved_parameter_type_rule, rule, lp);
    }
    for lookahead in [lp, rp, comma, star, amp, andand, eq, ellipsis] {
        g.allow_conflict(
            unresolved_parameter_type_rule,
            primary_identifier_rule,
            lookahead,
        );
    }
    for lookahead in [rp, comma] {
        g.allow_conflict(macro_type_rule, unnamed_parameter_rule, lookahead);
        g.allow_conflict(
            pointer_macro_type_rule,
            unnamed_pointer_parameter_rule,
            lookahead,
        );
        g.allow_conflict(expression_macro_arg_rule, comma_assignment_rule, lookahead);
        g.allow_conflict(expression_macro_arg_rule, recursive_comma_rule, lookahead);
    }
    g.allow_conflict(primary_identifier_rule, pointer_star_rule, star);
    g.allow_conflict(unresolved_member_type_rule, pointer_star_rule, star);
    g.allow_conflict(unresolved_member_type_rule, pointer_amp_rule, amp);
    g.allow_conflict(primary_identifier_rule, pointer_amp_rule, amp);
    g.allow_conflict(known_type_rule, parenthesized_initializer_rule, lp);
    for type_rule in [
        known_type_rule,
        bound_qualified_type_rule,
        nested_bound_qualified_type_rule,
    ] {
        g.allow_conflict(type_rule, shadowing_declarator_rule, lp);
    }
    g.allow_conflict(known_type_rule, c_style_cast_rules[1], rp);
    g.allow_conflict(primitive_type_rule, c_style_cast_rules[0], rp);
    g.allow_conflict(primitive_type_rule, pointer_star_rule, star);
    g.allow_conflict(primitive_type_rule, pointer_amp_rule, amp);
    g.allow_conflict(known_type_rule, pointer_star_rule, star);
    g.allow_conflict(known_type_rule, pointer_amp_rule, amp);
    g.allow_conflict(known_type_rule, empty_parameters_rule, lp);
    g.allow_conflict(bound_template_member_type_rule, empty_parameters_rule, lp);
    g.allow_conflict(known_type_rule, global_type_rule, scope);
    g.allow_conflict(primitive_type_rule, global_type_rule, scope);
    g.allow_conflict(dependent_type_spec_rule, nested_dependent_type_rule, scope);
    for shift in [nested_qualified_type_rule, qualified_data_rules[2]]
        .into_iter()
        .chain(qualified_special_function_rules[2])
    {
        g.allow_conflict(qualified_type_spec_rule, shift, scope);
    }
    let scoped_name_reductions = [
        macro_identifier_rule,
        declaration_modifier_rule,
        unresolved_member_type_rule,
        unresolved_parameter_type_rule,
        global_type_rule,
        primary_identifier_rule,
    ];
    for (index, first) in scoped_name_reductions.into_iter().enumerate() {
        for second in &scoped_name_reductions[index + 1..] {
            g.allow_conflict(first, *second, scope);
        }
    }
    for shift in [
        qualified_type_rule,
        member_pointer_rules[0],
        qualified_data_rules[0],
        prototype_scope_rule,
    ]
    .into_iter()
    .chain(qualified_special_function_rules[0])
    {
        for reduction in scoped_name_reductions {
            g.allow_conflict(reduction, shift, scope);
        }
    }
    for shift in [
        member_pointer_rules[1],
        qualified_data_rules[1],
        bound_prototype_scope_rule,
        bound_field_scope_rule,
    ]
    .into_iter()
    .chain(qualified_special_function_rules[1])
    {
        g.allow_conflict(known_type_rule, shift, scope);
    }
    g.allow_conflict(declaration_modifier_rule, empty_parameters_rule, lp);
    g.allow_conflict(declaration_modifier_rule, unresolved_return_rule, lp);
    g.allow_conflict(
        declaration_modifier_rule,
        unresolved_return_rule,
        k_operator,
    );
    g.allow_conflict(qualified_type_rule, prototype_scope_rule, scope);
    g.allow_conflict(bound_qualified_type_rule, bound_prototype_scope_rule, scope);
    g.allow_conflict(enum_tag_rule, qualified_type_rule, scope);
    g.allow_conflict(qualified_type_rule, empty_parameters_rule, lp);
    g.allow_conflict(nested_bound_qualified_type_rule, empty_parameters_rule, lp);
    g.allow_conflict(bound_qualified_type_rule, empty_parameters_rule, lp);
    g.allow_conflict(nested_qualified_type_rule, empty_parameters_rule, lp);
    g.allow_conflict(qualified_type_rule, template_declarator_rule, lt);
    g.allow_conflict(
        bound_qualified_type_rule,
        bound_template_declarator_rule,
        lt,
    );
    g.allow_conflict(template_type_rule, template_declarator_rule, lp);
    g.allow_conflict(bound_template_type_rule, bound_template_declarator_rule, lp);
    g.allow_conflict(template_type_rule, template_declarator_rule, scope);
    g.allow_conflict(
        bound_template_type_rule,
        bound_template_declarator_rule,
        scope,
    );
    for (reduction, shift) in [bound_template_type_rule, empty_bound_template_type_rule]
        .into_iter()
        .zip(bound_template_field_rules)
    {
        g.allow_conflict(reduction, shift, scope);
    }
    g.allow_conflict(noexcept_rule, noexcept_expression_rule, lp);
    g.allow_conflict(declarator_identifier_rule, empty_parameters_rule, lp);
    g.allow_conflict(grouped_declarator_rule, empty_parameters_rule, lp);
    g.allow_conflict(pointer_grouped_declarator_rule, empty_parameters_rule, lp);
    g.allow_conflict(empty_parameters_rule, empty_member_macro_rule, semi);
    for rule in qualified_data_rules {
        g.allow_conflict(rule, empty_parameters_rule, lp);
    }
    g.allow_conflict(pointer_declarator_rule, empty_parameters_rule, lp);
    g.allow_conflict(pointer_declarator_rule, declaration_modifier_rule, lp);
    g.allow_conflict(declarator_identifier_rule, parameters_rule, lp);
    g.allow_conflict(declarator_identifier_rule, declaration_modifier_rule, lp);
    g.allow_conflict(declarator_function_rule, body_rule, lb);
    g.allow_conflict(declarator_function_rule, deleted_function_rule, eq);
    g.allow_conflict(declarator_function_rule, defaulted_function_rule, eq);
    for lookahead in [
        semi, comma, lp, rp, star, amp, andand, gt, eq, lbracket, ellipsis, scope,
    ] {
        g.allow_conflict(template_type_rule, template_id_rule, lookahead);
        g.allow_conflict(empty_template_type_rule, empty_template_id_rule, lookahead);
    }
    for lookahead in [
        scope, lt, semi, comma, lp, rp, star, amp, andand, gt, eq, lbracket, ellipsis,
    ] {
        g.allow_conflict(global_type_rule, global_field_rule, lookahead);
        g.allow_conflict(global_type_rule, bound_field_scope_rule, lookahead);
        for field_rule in bound_template_field_rules {
            g.allow_conflict(global_type_rule, field_rule, lookahead);
        }
        if lookahead != scope {
            g.allow_conflict(global_type_rule, qualified_type_rule, lookahead);
        }
        g.allow_conflict(global_type_rule, nested_qualified_type_rule, lookahead);
    }
    g.allow_conflict(nested_qualified_type_rule, primary_identifier_rule, scope);
    g.allow_conflict(template_id_rule, relational_lt_rule, lt);
    g.allow_conflict(template_id_rule, primary_identifier_rule, lt);
    g.allow_conflict(template_id_rule, field_scope_rule, lt);
    g.allow_conflict(qualified_template_rule, field_scope_rule, lt);
    g.allow_conflict(qualified_template_rule, relational_lt_rule, lt);
    g.allow_conflict(field_scope_rule, relational_lt_rule, lt);
    g.allow_conflict(qualified_template_rule, postfix_field_rule, lt);
    g.allow_conflict(empty_template_id_rule, relational_lt_rule, lt);
    g.allow_conflict(empty_template_id_rule, primary_identifier_rule, lt);
    g.allow_conflict(empty_template_id_rule, field_scope_rule, lt);
    g.allow_conflict(empty_qualified_template_rule, field_scope_rule, lt);
    g.allow_conflict(empty_qualified_template_rule, relational_lt_rule, lt);
    g.allow_conflict(empty_qualified_template_rule, postfix_field_rule, lt);
    g.bind_name(class, 1, type_id);
    // Class members must see the declared type before the class body is reduced.
    g.bind_name(class_name, 0, type_id);
    g.bind_name(elaborated_type, 1, type_id);
    g.bind_name(union_specifier, 1, type_id);
    g.bind_name(enum_specifier, 1, type_id);
    g.bind_name(enum_name, 0, type_id);
    g.bind_name(shadowing_declarator, 0, raw_id);
    g.bind_name(alias, 1, type_id);
    g.bind_name(type_definition, 2, type_id);
    g.bind_name(template_parameter, 1, type_id);
    g.bind_name(template_parameter_pack, 2, type_id);
    g.bind_name(template_template_parameter, 2, type_id);
    g.bind_name(template_template_parameter_pack, 3, type_id);
    // Close the inner parameter scope before binding the outer template name.
    g.scope_on_shift(template_template_header, k_template, 0, 1);
    g.pop_scope_on_reduce(template_template_header, 1);
    g.scope_on_shift(template, k_template, 0, 1);
    g.pop_scope_on_reduce(template, 1);
    g.scope_on_shift(constructor_template, k_template, 0, 1);
    g.pop_scope_on_reduce(constructor_template, 1);
    g.scope_on_shift(conversion_template, k_template, 0, 1);
    g.pop_scope_on_reduce(conversion_template, 1);
    g.scope_on_shift(instantiation, k_template, 0, 1);
    g.pop_scope_on_reduce(instantiation, 1);
    for scoped in [
        namespace,
        class,
        anonymous_class,
        union_specifier,
        anonymous_union,
    ] {
        g.scope_on_shift(scoped, lb, 0, 1);
        g.scope_on_shift(scoped, rb, 1, 0);
    }
    // Initializers and block arguments can share the same brace shifts.
    for scoped in [body, initializer] {
        g.scope_on_shift(scoped, lb, 0, 1);
        g.scope_on_shift(scoped, rb, 1, 0);
    }

    g.start(source);
    g.compile()
}

fn identifier() -> Regex {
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

fn number() -> Regex {
    let digit = Regex::range(b'0', b'9');
    let tail = |digit: Regex| {
        Regex::choice([digit.clone(), Regex::sequence([Regex::byte(b'\''), digit])]).zero_or_more()
    };
    let separated = |digit: Regex| Regex::sequence([digit.clone(), tail(digit)]);
    let digits = separated(digit.clone());
    let hex_digits = separated(Regex::choice([
        digit.clone(),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]));
    let unsigned = Regex::bytes(b"uU");
    let width = Regex::choice(["l", "L", "ll", "LL", "z", "Z"].map(Regex::literal));
    let integer_suffix = Regex::choice([
        unsigned.clone(),
        width.clone(),
        Regex::sequence([unsigned.clone(), width.clone()]),
        Regex::sequence([width, unsigned]),
    ])
    .optional();
    let integer = Regex::sequence([
        Regex::choice([
            Regex::sequence([Regex::range(b'1', b'9'), tail(digit)]),
            Regex::sequence([Regex::byte(b'0'), tail(Regex::range(b'0', b'7'))]),
            Regex::sequence([Regex::byte(b'0'), Regex::bytes(b"xX"), hex_digits.clone()]),
            Regex::sequence([
                Regex::byte(b'0'),
                Regex::bytes(b"bB"),
                separated(Regex::bytes(b"01")),
            ]),
        ]),
        integer_suffix,
    ]);
    let exponent = |marker| {
        Regex::sequence([
            Regex::bytes(marker),
            Regex::bytes(b"+-").optional(),
            digits.clone(),
        ])
    };
    let significand = |digits: Regex| {
        Regex::choice([
            Regex::sequence([digits.clone(), Regex::byte(b'.'), digits.clone().optional()]),
            Regex::sequence([Regex::byte(b'.'), digits]),
        ])
    };
    let float_suffix = Regex::bytes(b"fFlL").optional();
    let decimal_float = Regex::sequence([
        Regex::choice([
            Regex::sequence([significand(digits.clone()), exponent(b"eE").optional()]),
            Regex::sequence([digits.clone(), exponent(b"eE")]),
        ]),
        float_suffix.clone(),
    ]);
    let hex_float = Regex::sequence([
        Regex::byte(b'0'),
        Regex::bytes(b"xX"),
        Regex::choice([significand(hex_digits.clone()), hex_digits]),
        exponent(b"pP"),
        float_suffix,
    ]);
    Regex::choice([integer, decimal_float, hex_float])
}

fn preprocessing_number() -> Regex {
    let digit = Regex::range(b'0', b'9');
    let word = Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::byte(b'_'),
        digit.clone(),
    ]);
    Regex::sequence([
        Regex::choice([digit.clone(), Regex::sequence([Regex::byte(b'.'), digit])]),
        Regex::choice([
            word.clone(),
            Regex::byte(b'.'),
            Regex::sequence([Regex::byte(b'\''), word]),
            Regex::sequence([Regex::bytes(b"eEpP"), Regex::bytes(b"+-")]),
        ])
        .zero_or_more(),
    ])
}

fn quoted(quote: u8) -> Regex {
    Regex::sequence([
        Regex::byte(quote),
        Regex::choice([
            Regex::sequence([Regex::byte(b'\\'), Regex::range(1, 127)]),
            not_bytes(&[quote, b'\\', b'\n', b'\r']),
        ])
        .zero_or_more(),
        Regex::byte(quote),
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
    use asast::{Language, Parser};

    fn language() -> Language<'static> {
        Language::from_grammar(tables()).expect("valid C++ grammar tables")
    }

    fn parse(source: &str) -> asast::Tree<'static> {
        Parser::new(language())
            .parse(source)
            .expect("parse completes")
    }

    fn collect_kinds(node: asast::NodeRef<'_, '_>, output: &mut Vec<String>) {
        output.push(node.kind().to_owned());
        for child in node.children() {
            collect_kinds(child, output);
        }
    }

    #[test]
    fn grammar_is_immutable_and_has_named_root() {
        assert_eq!(grammar() as *const _, grammar() as *const _);
        let language = language();
        assert!(language.symbol_for_name("translation_unit").is_some());
    }

    #[test]
    fn native_contextual_names_keep_source_bound_types() {
        let mut g = GrammarBuilder::new();
        g.skip("whitespace", Regex::bytes(b" \t\r\n").one_or_more());
        let class = g.terminal("class", Regex::literal("class"), false);
        let int = g.terminal("int", Regex::literal("int"), false);
        let module = g.terminal("module", Regex::literal("module"), false);
        let import = g.terminal("import", Regex::literal("import"), false);
        let raw = g.terminal("identifier", identifier(), true);
        let ty = g.terminal("type_identifier", Regex::choice([]), true);
        let dot = g.terminal(".", Regex::byte(b'.'), false);
        let semi = g.terminal(";", Regex::byte(b';'), false);
        let document = g.nonterminal("document", true);
        let items = g.nonterminal("items", false);
        let item = g.nonterminal("item", false);
        let name = g.nonterminal("name", false);
        let class_decl = g.nonterminal("class_declaration", true);
        let value_decl = g.nonterminal("value_declaration", true);
        let type_use = g.nonterminal("type_use", true);
        let expression = g.nonterminal("expression_statement", true);
        let field = g.nonterminal("field_expression", true);
        g.production(document, [items]);
        g.production(items, []);
        g.production(items, [items, item]);
        for node in [class_decl, value_decl, type_use, expression] {
            g.production(item, [node]);
        }
        for token in [raw, module, import] {
            g.production(name, [token]);
            g.classify_names(token);
        }
        g.production(class_decl, [class, name, semi]);
        g.production(value_decl, [int, name, semi]);
        g.production(type_use, [ty, name, semi]);
        g.production(expression, [name, semi]);
        g.production(expression, [field, semi]);
        g.production(field, [name, dot, name]);
        g.bind_name(class_decl, 1, ty);
        g.start(document);
        let tables = g.compile().unwrap();
        let language = Language::from_grammar(&tables).unwrap();
        let image = asast::PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
        let type_symbol = language.symbol_for_name("type_identifier").unwrap();
        for (source, typed) in [
            (
                "int module; int import; module; import; object.module; object.import;",
                None,
            ),
            ("class Item; Item object;", Some("Item")),
            (
                "class module; module object; object.import;",
                Some("module"),
            ),
            (
                "class import; import object; object.module;",
                Some("import"),
            ),
        ] {
            let mut parser = Parser::new(language);
            let tree = parser.parse(source).unwrap();
            let loaded = Parser::new(image.language()).parse(source).unwrap();
            assert_eq!(tree.statistics().errors, 0, "{source}");
            assert_eq!(tree.source(), source);
            assert_eq!(tree.nodes(), loaded.nodes());
            let type_nodes = tree
                .nodes()
                .iter()
                .filter(|node| node.symbol == type_symbol)
                .collect::<Vec<_>>();
            assert_eq!(type_nodes.len(), usize::from(typed.is_some()), "{source}");
            if let Some(text) = typed {
                let node = type_nodes[0];
                assert_eq!(
                    &source[node.start_byte as usize..node.end_byte as usize],
                    text
                );
            }
            let changed = format!("{source} int extra;");
            let reparsed = parser
                .reparse(
                    &changed,
                    asast::Edit {
                        start_byte: source.len() as u32,
                        old_end_byte: source.len() as u32,
                        new_end_byte: changed.len() as u32,
                    },
                )
                .unwrap();
            let fresh = Parser::new(language).parse(&changed).unwrap();
            assert_eq!(reparsed.statistics().errors, 0);
            assert_eq!(reparsed.nodes(), fresh.nodes());
        }
        for source in ["module object;", "import object;", "Item object;"] {
            let tree = Parser::new(language).parse(source).unwrap();
            let loaded = Parser::new(image.language()).parse(source).unwrap();
            assert!(tree.statistics().errors > 0, "{source}");
            assert_eq!(tree.nodes(), loaded.nodes());
        }
    }

    #[test]
    fn native_committed_shift_probe_keeps_images_and_reparses() {
        let mut g = GrammarBuilder::new();
        let head = g.terminal("head", Regex::byte(b'a'), true);
        let separator = g.terminal("separator", Regex::byte(b';'), false);
        let tail = g.terminal("tail", Regex::bytes(b"bc"), true);
        let document = g.nonterminal("document", true);
        let pair = g.nonterminal("pair", true);
        let prefix = g.nonterminal("prefix", true);
        g.production(document, [pair, tail]);
        g.production(document, [prefix, separator]);
        let shifted = g.production_id(pair, [head, separator]);
        let reduced = g.production_id(prefix, [head]);
        g.commit_shift(reduced, shifted, separator);
        g.start(document);
        let tables = g.compile().unwrap();
        let language = Language::from_grammar(&tables).unwrap();
        let image = asast::PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
        let mut parser = Parser::new(language);
        let tree = parser.parse("a;b").unwrap();
        let loaded = Parser::new(image.language()).parse("a;b").unwrap();
        assert_eq!(tree.statistics().errors, 0);
        assert_eq!(tree.nodes(), loaded.nodes());
        let reparsed = parser
            .reparse(
                "a;c",
                asast::Edit {
                    start_byte: 2,
                    old_end_byte: 3,
                    new_end_byte: 3,
                },
            )
            .unwrap();
        let fresh = Parser::new(language).parse("a;c").unwrap();
        assert_eq!(reparsed.statistics().errors, 0);
        assert_eq!(reparsed.source(), "a;c");
        assert_eq!(reparsed.nodes(), fresh.nodes());
        let rejected = Parser::new(language).parse("a;").unwrap();
        let loaded_rejected = Parser::new(image.language()).parse("a;").unwrap();
        assert!(rejected.statistics().errors > 0);
        assert_eq!(rejected.nodes(), loaded_rejected.nodes());
    }

    #[test]
    fn native_shift_owner_probe_requires_agreement_per_state_and_terminal() {
        for (shared, annotate_comparison) in [(false, false), (true, false), (true, true)] {
            let mut g = GrammarBuilder::new();
            g.skip("whitespace", Regex::bytes(b" \t\r\n").one_or_more());
            let ret = g.terminal("return", Regex::literal("return"), false);
            let id = g.terminal("identifier", Regex::range(b'a', b'z').one_or_more(), true);
            let lt = g.terminal("<", Regex::literal("<"), false);
            let gt = g.terminal(">", Regex::literal(">"), false);
            let shr = g.terminal(">>", Regex::literal(">>"), false);
            let lp = g.terminal("(", Regex::literal("("), false);
            let rp = g.terminal(")", Regex::literal(")"), false);
            let semi = g.terminal(";", Regex::literal(";"), false);
            let document = g.nonterminal("document", true);
            let ty = g.nonterminal("template_type", true);
            let arg = g.nonterminal("template_argument", true);
            let comparison = g.nonterminal("comparison_expression", true);
            let shift = g.nonterminal("shift_expression", true);
            g.production(document, [ty, id, semi]);
            if shared {
                g.production(document, [comparison, semi]);
            } else {
                g.production(document, [ret, comparison, semi]);
            }
            g.production(document, [ret, shift, semi]);
            g.production(ty, [id]);
            g.production(ty, [id, lt, arg, gt]);
            g.production(arg, [ty]);
            g.production(arg, [lp, shift, rp]);
            g.production(comparison, [id, lt, id]);
            g.production(shift, [id]);
            g.production(shift, [id, shr, id]);
            g.scope_on_shift(ty, lt, 0, 1);
            g.scope_on_shift(ty, gt, 1, 0);
            if annotate_comparison {
                g.scope_on_shift(comparison, lt, 0, 1);
                g.pop_scope_on_reduce(comparison, 1);
            }
            g.start(document);
            if shared && !annotate_comparison {
                assert!(matches!(
                    g.compile(),
                    Err(asast_grammar::CompileError::InvalidGrammar(message))
                        if message.contains("conflicting scope events for shift")
                            && message.contains("\"<\"")
                ));
                continue;
            }
            let tables = g.compile().unwrap();
            let language = Language::from_grammar(&tables).unwrap();
            let context = tables.as_context_abi().unwrap();
            let common = &context.modes.common;
            let cells = common.state_count as usize * common.terminal_count as usize;
            // SAFETY: The compiled grammar owns both state-by-terminal arrays.
            let actions = unsafe { std::slice::from_raw_parts(common.parse_actions, cells) };
            // SAFETY: The scope table has the same state-by-terminal shape.
            let scopes = unsafe { std::slice::from_raw_parts(context.scope_actions, cells) };
            let terminal = language.symbol_for_name("<").unwrap() as usize;
            let events = (0..common.state_count as usize)
                .filter_map(|state| {
                    let cell = state * common.terminal_count as usize + terminal;
                    (actions[cell] > 0 && actions[cell] != asast_abi::ACCEPT)
                        .then_some(scopes[cell])
                })
                .collect::<Vec<_>>();
            assert!(events.contains(&(1 << 16)));
            assert_eq!(events.contains(&0), !annotate_comparison);
            let image = asast::PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
            let comparison_source = if shared { "a < b;" } else { "return a < b;" };
            for (source, clean) in [
                (comparison_source, true),
                ("a<b<c> > value;", true),
                ("a<b<c>> value;", false),
                ("return x >> y;", true),
                ("return x > > y;", false),
                ("a<b<(x >> y)> > value;", true),
            ] {
                let tree = Parser::new(language).parse(source).unwrap();
                let loaded = Parser::new(image.language()).parse(source).unwrap();
                assert_eq!(tree.statistics().errors == 0, clean, "{source}");
                assert_eq!(tree.source(), source);
                assert_eq!(tree.nodes(), loaded.nodes());
            }
            let mut parser = Parser::new(language);
            let source = "a<b<c> > value;";
            assert_eq!(parser.parse(source).unwrap().statistics().errors, 0);
            let changed = "a<b<c> > other;";
            let start = source.find("value").unwrap() as u32;
            let reparsed = parser
                .reparse(
                    changed,
                    asast::Edit {
                        start_byte: start,
                        old_end_byte: start + 5,
                        new_end_byte: start + 5,
                    },
                )
                .unwrap();
            let fresh = Parser::new(language).parse(changed).unwrap();
            assert_eq!(reparsed.statistics().errors, 0);
            assert_eq!(reparsed.source(), changed);
            assert_eq!(reparsed.nodes(), fresh.nodes());
        }
    }

    #[test]
    fn native_prefix_alternative_keeps_actions_spans_images_and_reparses() {
        for modes in [false, true] {
            let mut g = GrammarBuilder::new();
            g.skip("whitespace", Regex::bytes(b" \t\r\n").one_or_more());
            let ret = g.terminal("return", Regex::literal("return"), false);
            let id = g.terminal(
                "identifier",
                Regex::choice([
                    Regex::range(b'a', b'z').one_or_more(),
                    Regex::literal("\u{e9}"),
                ]),
                true,
            );
            let lt = g.terminal("<", Regex::literal("<"), false);
            let gt = g.terminal(">", Regex::literal(">"), false);
            let shr = g.terminal(">>", Regex::literal(">>"), false);
            let lp = g.terminal("(", Regex::literal("("), false);
            let rp = g.terminal(")", Regex::literal(")"), false);
            let semi = g.terminal(";", Regex::literal(";"), false);
            if modes {
                let other = g.lexer_mode("OTHER");
                g.copy_lexer_mode(asast_grammar::LexerMode::DEFAULT, other);
                g.mode_action(
                    asast_grammar::LexerMode::DEFAULT,
                    ret,
                    asast_grammar::ModeAction {
                        operation: asast_abi::MODE_SWITCH,
                        target: other.id(),
                    },
                );
                g.mode_action(
                    other,
                    semi,
                    asast_grammar::ModeAction {
                        operation: asast_abi::MODE_SWITCH,
                        target: 0,
                    },
                );
            }
            let document = g.nonterminal("document", true);
            let ty = g.nonterminal("template_type", true);
            let arg = g.nonterminal("template_argument", true);
            let shift = g.nonterminal("shift_expression", true);
            g.production(document, [ty, id, semi]);
            g.production(document, [ret, ty, id, semi]);
            g.production(document, [ret, shift, semi]);
            g.production(ty, [id]);
            g.production(ty, [id, lt, arg, gt]);
            g.production(arg, [ty]);
            g.production(arg, [lp, shift, rp]);
            g.production(shift, [id]);
            g.production(shift, [id, shr, id]);
            g.scope_on_shift(ty, lt, 0, 1);
            g.scope_on_shift(ty, gt, 1, 0);
            g.prefix_alternative(shr, gt, 1);
            g.start(document);
            let tables = g.compile().unwrap();
            let common = tables.as_abi();
            assert_eq!(common.abi_version, asast_abi::PREFIX_ABI_VERSION);
            let cells = common.state_count as usize * common.terminal_count as usize;
            // SAFETY: The owner stores the complete state-by-terminal action table.
            let actions = unsafe { std::slice::from_raw_parts(common.parse_actions, cells) };
            let raw = tables.symbol_id(shr).unwrap() as usize;
            let replacement = tables.symbol_id(gt).unwrap() as usize;
            assert!(
                actions
                    .chunks(common.terminal_count as usize)
                    .any(|row| { row[raw] == 0 && row[replacement] < 0 })
            );
            let language = Language::from_grammar(&tables).unwrap();
            let bytes = language.to_bytes();
            let image = asast::PrecompiledGrammar::from_bytes(&bytes).unwrap();
            assert_eq!(image.language().to_bytes(), bytes);
            for (source, clean) in [
                ("a<b<c> > value;", true),
                ("a<b<c>> value;", true),
                ("a<b<c<d>>>value;", true),
                ("a<b<\u{e9}>> value;", true),
                ("return a<b<c>> value;", true),
                ("return x >> y;", true),
                ("return x > > y;", false),
                ("a<b<(x >> y)>> value;", true),
                ("a<b<c> value;", false),
                ("a<b<c>>>value;", false),
                ("a<b<c>>", false),
                ("a<b<(x >>)>> value;", false),
            ] {
                let tree = Parser::new(language).parse(source).unwrap();
                let loaded = Parser::new(image.language()).parse(source).unwrap();
                assert_eq!(tree.statistics().errors == 0, clean, "{source}");
                assert_eq!(tree.statistics().reused_tokens, 0);
                assert_eq!(tree.source(), source);
                assert_eq!(tree.nodes(), loaded.nodes());
                for node in tree.nodes() {
                    if node.symbol == replacement as u32 {
                        assert_eq!(node.end_byte, node.start_byte + 1);
                        assert_eq!(
                            &source.as_bytes()[node.start_byte as usize..node.end_byte as usize],
                            b">"
                        );
                    }
                }
            }
            let mut previous = "a<b<c>> value;";
            let mut parser = Parser::new(language);
            assert_eq!(parser.parse(previous).unwrap().statistics().errors, 0);
            for changed in ["a<b<c> > value;", "a<b<c<d>>> value;", "a<b<c>> value;"] {
                let reparsed = parser
                    .reparse(
                        changed,
                        asast::Edit {
                            start_byte: 0,
                            old_end_byte: previous.len() as u32,
                            new_end_byte: changed.len() as u32,
                        },
                    )
                    .unwrap();
                let fresh = Parser::new(language).parse(changed).unwrap();
                assert_eq!(reparsed.statistics().errors, 0);
                assert_eq!(reparsed.statistics().reused_tokens, 0);
                assert_eq!(reparsed.nodes(), fresh.nodes());
                previous = changed;
            }
        }
    }

    #[test]
    fn native_prefix_alternative_preserves_raw_reductions() {
        let mut g = GrammarBuilder::new();
        let head = g.terminal("head", Regex::byte(b'a'), true);
        let raw = g.terminal("raw", Regex::literal(">>"), false);
        let prefix = g.terminal("prefix", Regex::literal(">"), false);
        let semi = g.terminal(";", Regex::byte(b';'), false);
        let document = g.nonterminal("document", true);
        let first = g.nonterminal("prefix_reduction", true);
        let second = g.nonterminal("raw_reduction", true);
        g.production(document, [first, prefix, prefix, semi]);
        g.production(document, [second, raw, semi]);
        g.production(first, [head]);
        g.production(second, [head]);
        g.prefix_alternative(raw, prefix, 1);
        g.start(document);
        let tables = g.compile().unwrap();
        let language = Language::from_grammar(&tables).unwrap();
        let image = asast::PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
        for language in [language, image.language()] {
            let tree = Parser::new(language).parse("a>>;").unwrap();
            assert_eq!(tree.statistics().errors, 0);
            let mut kinds = Vec::new();
            collect_kinds(tree.root(), &mut kinds);
            assert!(kinds.iter().any(|kind| kind == "raw_reduction"));
            assert!(!kinds.iter().any(|kind| kind == "prefix_reduction"));
        }
    }

    #[test]
    fn native_prefix_alternative_checks_utf8_boundaries() {
        for bytes in [1, 2] {
            let mut g = GrammarBuilder::new();
            let raw = g.terminal("raw", Regex::literal("\u{e9}>"), false);
            let prefix = g.terminal("prefix", Regex::literal("\u{e9}"), true);
            let end = g.terminal("end", Regex::byte(b'>'), false);
            let document = g.nonterminal("document", true);
            g.production(document, [prefix, end]);
            g.prefix_alternative(raw, prefix, bytes);
            g.start(document);
            let tables = g.compile().unwrap();
            let language = Language::from_grammar(&tables).unwrap();
            let image = asast::PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
            for language in [language, image.language()] {
                let result = Parser::new(language).parse("\u{e9}>");
                if bytes == 1 {
                    assert!(result.is_err());
                } else {
                    let tree = result.unwrap();
                    assert_eq!(tree.statistics().errors, 0);
                    assert_eq!(tree.root().child(0).unwrap().byte_range(), 0..2);
                    assert_eq!(tree.root().child(1).unwrap().byte_range(), 2..3);
                }
            }
        }
    }

    #[test]
    fn native_longest_match_probe_preserves_shift_tokens() {
        let mut g = GrammarBuilder::new();
        g.skip("whitespace", Regex::bytes(b" \t\r\n").one_or_more());
        let int = g.terminal("int", Regex::literal("int"), false);
        let ret = g.terminal("return", Regex::literal("return"), false);
        let id = g.terminal("identifier", Regex::range(b'a', b'z').one_or_more(), true);
        let lt = g.terminal("<", Regex::literal("<"), false);
        let gt = g.terminal(">", Regex::literal(">"), false);
        let shr = g.terminal(">>", Regex::literal(">>"), false);
        let lp = g.terminal("(", Regex::literal("("), false);
        let rp = g.terminal(")", Regex::literal(")"), false);
        let lb = g.terminal("{", Regex::literal("{"), false);
        let rb = g.terminal("}", Regex::literal("}"), false);
        let semi = g.terminal(";", Regex::literal(";"), false);
        let source = g.nonterminal("translation_unit", true);
        let ty = g.nonterminal("template_type", true);
        let arg = g.nonterminal("template_argument", true);
        let shift = g.nonterminal("shift_expression", true);
        g.production(source, [ty, id, semi]);
        g.production(source, [int, id, lp, rp, lb, ret, shift, semi, rb]);
        g.production(ty, [id]);
        g.production(ty, [id, lt, arg, gt]);
        g.production(arg, [ty]);
        g.production(arg, [lp, shift, rp]);
        g.production(shift, [id]);
        g.production(shift, [id, shr, id]);
        g.start(source);
        let tables = g.compile().unwrap();
        let language = Language::from_grammar(&tables).unwrap();
        let image = asast::PrecompiledGrammar::from_bytes(&language.to_bytes()).unwrap();
        for (source, clean) in [
            ("a<b<c> > value;", true),
            ("a<b<c>> value;", false),
            ("int f() { return x >> y; }", true),
            ("int f() { return x > > y; }", false),
            ("a<b<(x >> y)> > value;", true),
            ("a<b<(x >> y)>> value;", false),
            ("a<b<c> value;", false),
        ] {
            let tree = Parser::new(language).parse(source).unwrap();
            let loaded = Parser::new(image.language()).parse(source).unwrap();
            assert_eq!(tree.nodes(), loaded.nodes());
            assert_eq!(tree.source(), source);
            assert_eq!(tree.statistics().errors == 0, clean, "{source}");
            println!(
                "longest_match_probe clean={clean} errors={} source={source:?}",
                tree.statistics().errors,
            );
        }
    }

    #[test]
    fn structured_declarations_classes_and_function_bodies_keep_source() {
        let source = "namespace demo { struct Point { int x; int y; }; Point origin; int sum(int a, int b) { return a + b; } }";
        let tree = parse(source);
        assert!(!tree.root().has_error(), "{}", tree.root().kind());
        assert_eq!(tree.source(), source);
        assert_eq!(tree.root().byte_range(), 0..source.len());
        let class_text = "struct Point { int x; int y; };";
        let class_start = source.find(class_text).unwrap();
        let class = tree
            .root()
            .named_descendant_for_byte_range(class_start, class_start + class_text.len());
        assert_eq!(class.kind(), "class_specifier");
        assert_eq!(class.text(), class_text.as_bytes());
        assert_eq!(
            class.byte_range(),
            class_start..class_start + class_text.len()
        );
        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        for expected in [
            "namespace_definition",
            "class_specifier",
            "field_declaration",
            "function_definition",
            "return_statement",
            "additive_expression",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}: {names:?}"
            );
        }
    }

    #[test]
    fn expressions_and_statements_are_structured_and_malformed_input_is_reported() {
        let source =
            "int main() { int value = 1 + 2 * 3; if (value > 2) return value; else return 0; }";
        let tree = parse(source);
        assert!(!tree.root().has_error());
        assert_eq!(tree.source(), source);
        let malformed = parse("int main() { return (1 + 2; }");
        assert!(malformed.root().has_error());
    }

    #[test]
    fn lambda_capture_parameters_and_body_are_retained() {
        let source =
            "int main() { auto add = [&base](int value) { return base + value; }; return add(2); }";
        let tree = parse(source);
        assert!(!tree.root().has_error());
        assert_eq!(tree.source(), source);
        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        assert!(names.iter().any(|name| name == "lambda_expression"));
        assert!(names.iter().any(|name| name == "lambda_capture"));
    }

    #[test]
    fn class_templates_retain_parameter_and_definition_nodes() {
        let source = "template<class T> struct Box { int size; };";
        let tree = parse(source);
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_eq!(tree.source(), source);
        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        for expected in [
            "template_declaration",
            "template_parameter",
            "class_specifier",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}: {names:?}"
            );
        }
    }

    #[test]
    fn declared_class_and_template_parameter_names_are_types() {
        let source = "struct Widget {}; Widget value; template<class T> struct Box { T element; }; int f() { Unknown * value; return 0; }";
        let tree = parse(source);
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        assert!(names.iter().any(|name| name == "type_identifier"));
        assert!(names.iter().any(|name| name == "multiplicative_expression"));
    }

    #[test]
    fn dependent_qualified_type_keeps_its_node_span_and_rejects_malformed_name() {
        let source = include_str!("../corpus/dependent-qualified-type.cpp");
        let tree = parse(source);
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        let start = source.find("typename T::A").unwrap();
        let end = start + "typename T::A".len();
        let dependent = tree.root().named_descendant_for_byte_range(start, end);
        assert_eq!(dependent.kind(), "dependent_type");
        assert_eq!(dependent.byte_range(), start..end);
        assert_eq!(dependent.text(), b"typename T::A");
        assert_eq!(tree.source(), source);

        let malformed = parse("template<typename T> struct X { typename T::* pa; };");
        assert!(malformed.root().has_error(), "{}", malformed.sexp());
    }

    #[test]
    fn include_and_pragma_directives_are_structured_without_expansion() {
        let source = "#include <vector>\n#pragma once\nstruct Widget {}; Widget value;";
        let tree = parse(source);
        assert!(!tree.root().has_error());
        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        assert!(names.iter().any(|name| name == "preprocessor_include"));
        assert!(names.iter().any(|name| name == "header_name"));
        assert!(names.iter().any(|name| name == "preprocessor_pragma"));
    }

    #[test]
    fn switch_labels_and_fallthrough_statements_are_structured() {
        let source = "int choose(int value) { switch (value) { case 0: return 1; case 1: break; default: return 2; } return 0; }";
        let tree = parse(source);
        assert!(!tree.root().has_error());
        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        for expected in ["switch_statement", "switch_section", "return_statement"] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}: {names:?}"
            );
        }
    }

    #[test]
    fn declaration_for_initializer_is_structured_and_reparse_matches_fresh_parse() {
        let source =
            include_str!("../../../dataset/cpp/upstream/fmt/test/add-subdirectory-test/main.cc");
        let tree = parse(source);
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_eq!(tree.root().byte_range(), 0..source.len());
        assert_eq!(tree.source(), source);

        for (kind, text) in [
            ("declaration", "int i = 0;"),
            (
                "for_statement",
                "for (int i = 0; i < argc; ++i) fmt::print(\"{}: {}\\n\", i, argv[i]);",
            ),
            ("call_expression", "fmt::print(\"{}: {}\\n\", i, argv[i])"),
        ] {
            let start = source.find(text).unwrap();
            let node = tree
                .root()
                .named_descendant_for_byte_range(start, start + text.len());
            assert_eq!(node.kind(), kind);
            assert_eq!(node.byte_range(), start..start + text.len());
            assert_eq!(node.text(), text.as_bytes());
        }

        for malformed in [
            "int main() { for (int i = ; i < 1; ++i) {} }",
            "int main() { for (int i = 0 i < 1; ++i) {} }",
        ] {
            assert!(parse(malformed).root().has_error(), "{malformed}");
        }
        for control in [
            "int main() { for (; 1; ) {} for (1; 1; 1) {} }",
            "int main() { if (1) for (int i = 0; i < 1; ++i) if (1) return 1; else return 0; }",
        ] {
            assert!(
                !parse(control).root().has_error(),
                "{}",
                parse(control).sexp()
            );
        }

        let language = Language::from_grammar(tables()).unwrap();
        let image = language.to_bytes();
        let decoded = asast::PrecompiledGrammar::from_bytes(&image).unwrap();
        let mut incremental = Parser::new(decoded.language());
        let before = incremental.parse(source).unwrap();
        let changed = source.replace("int i = 0", "int j = 0");
        let changed_at = source.find("int i = 0").unwrap() as u32 + 4;
        let after = incremental
            .reparse(
                &changed,
                asast::Edit {
                    start_byte: changed_at,
                    old_end_byte: changed_at + 1,
                    new_end_byte: changed_at + 1,
                },
            )
            .unwrap();
        let fresh = parse(&changed);
        assert!(!before.root().has_error());
        assert!(!after.root().has_error());
        assert_eq!(after.root().byte_range(), fresh.root().byte_range());
        assert_eq!(after.nodes(), fresh.nodes());
    }

    #[test]
    fn fmt_float_fuzzer_uses_structured_qualified_types_linkage_and_templates() {
        let source = include_str!("../../../dataset/cpp/upstream/fmt/test/fuzzing/float.cc");
        for control in [
            "int f() { return std::isnan(value); }",
            "int f() { return std::numeric_limits<double>::is_iec559; }",
        ] {
            assert!(
                !parse(control).root().has_error(),
                "{}",
                parse(control).sexp()
            );
        }
        let tree = parse(source);
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_eq!(tree.root().byte_range(), 0..source.len());
        assert_eq!(tree.source(), source);

        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        for expected in [
            "qualified_type",
            "unresolved_type_specifier",
            "unresolved_parameter_type",
            "unresolved_parameter_type",
            "linkage_specification",
            "template_id_expression",
            "sizeof_expression",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}: {names:?}"
            );
        }

        for (kind, text) in [
            ("unresolved_type_specifier", "const uint8_t"),
            ("qualified_type", "fmt::string_view"),
            ("parameter_declaration", "size_t size"),
            ("template_id_expression", "std::numeric_limits<double>"),
            ("template_id_expression", "assign_from_buf<double>"),
            ("sizeof_expression", "sizeof(double)"),
        ] {
            let start = source.find(text).unwrap();
            let node = tree
                .root()
                .named_descendant_for_byte_range(start, start + text.len());
            assert_eq!(node.kind(), kind);
            assert_eq!(node.byte_range(), start..start + text.len());
            assert_eq!(node.text(), text.as_bytes());
        }

        let linkage_start = source.find("extern \"C\"").unwrap();
        let linkage_end = source.trim_end().len();
        let linkage = tree
            .root()
            .named_descendant_for_byte_range(linkage_start, linkage_end);
        assert_eq!(linkage.kind(), "linkage_specification");
        assert_eq!(linkage.byte_range(), linkage_start..linkage_end);
        assert_eq!(
            linkage.text(),
            &source.as_bytes()[linkage_start..linkage_end]
        );

        assert!(parse("extern \"C\" int f( { }").root().has_error());
        assert!(parse("int f() { fmt::; return 0; }").root().has_error());
        for control in [
            "int f() { return left < right; }",
            "int f() { return left < right < limit; }",
            "int f() { return std::isnan(value); }",
            "int f() { return std::numeric_limits<double>::is_iec559; }",
        ] {
            assert!(
                !parse(control).root().has_error(),
                "{}",
                parse(control).sexp()
            );
        }

        let language = Language::from_grammar(tables()).unwrap();
        let image = language.to_bytes();
        let decoded = asast::PrecompiledGrammar::from_bytes(&image).unwrap();
        let mut incremental = Parser::new(decoded.language());
        let before = incremental.parse(source).unwrap();
        let changed = source.replacen("return 0;", "return 1;", 1);
        let changed_at = source.find("return 0;").unwrap() as u32 + 7;
        let after = incremental
            .reparse(
                &changed,
                asast::Edit {
                    start_byte: changed_at,
                    old_end_byte: changed_at + 1,
                    new_end_byte: changed_at + 1,
                },
            )
            .unwrap();
        let fresh = parse(&changed);
        assert!(!before.root().has_error());
        assert!(!after.root().has_error());
        assert_eq!(after.nodes(), fresh.nodes());
    }

    #[test]
    fn class_constructors_destructors_and_operators_are_named_nodes() {
        let source =
            "struct Value { Value() {} ~Value() {} int operator+(int rhs) { return rhs; } };";
        let tree = parse(source);
        assert!(!tree.root().has_error());
        let mut names = Vec::new();
        collect_kinds(tree.root(), &mut names);
        for expected in [
            "constructor_definition",
            "destructor_definition",
            "operator_function_definition",
            "overloaded_operator",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}: {names:?}"
            );
        }
    }

    #[test]
    fn grammar_image_loads_and_reparse_matches_a_fresh_parse() {
        let language = Language::from_grammar(tables()).unwrap();
        let image = language.to_bytes();
        let decoded = asast::PrecompiledGrammar::from_bytes(&image).expect("decode grammar image");
        let source = include_str!("../corpus/dependent-qualified-type.cpp");
        let mut incremental = Parser::new(decoded.language());
        let before = incremental.parse(source).unwrap();
        let changed = source.replace("pa", "pb");
        let changed_at = (source.find("pa").unwrap() + 1) as u32;
        let edit = asast::Edit {
            start_byte: changed_at,
            old_end_byte: changed_at + 1,
            new_end_byte: changed_at + 1,
        };
        let after = incremental.reparse(&changed, edit).unwrap();
        let fresh = parse(&changed);
        assert!(!before.root().has_error());
        assert!(!after.root().has_error());
        assert_eq!(after.root().byte_range(), fresh.root().byte_range());
        assert_eq!(after.source(), fresh.source());
    }
}
