//! A useful Rust syntax subset for the assembly runtime.
//!
//! This grammar supports ASCII identifiers, functions, basic items, named
//! and tuple structs, enum payloads, simple generic declarations and bounds,
//! lifetimes, impl blocks, blocks, local bindings, control flow, paths, calls,
//! fields, indexing, references, and precedence-ordered expressions. It supports
//! balanced macro invocation groups and structured macro definitions.
//! It supports bounded trait declarations, generic impl
//! where clauses, and a limited match-pattern subset. Raw strings support
//! zero to three hashes. It omits nested comments and Unicode identifiers.
//! Block comments are not nested. Lexer keywords are reserved in all positions.

use std::sync::OnceLock;

use asast_abi::Grammar;
use asast_grammar::{GrammarBuilder, Limits, OwnedGrammar, Regex};

/// Returns immutable tables that remain valid for the life of the process.
pub fn grammar() -> &'static Grammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES
        .get_or_init(|| build().expect("valid built-in Rust grammar"))
        .as_abi()
}

fn build() -> Result<OwnedGrammar, asast_grammar::CompileError> {
    let mut g = GrammarBuilder::new();
    g.limits(Limits {
        max_lr_states: 16_384,
        max_lr_items: 8_000_000,
        ..Limits::default()
    });
    let mut tokens = Vec::new();
    let kws = [
        "fn", "let", "mut", "pub", "struct", "enum", "impl", "use", "mod", "const", "static",
        "type", "if", "else", "while", "for", "in", "loop", "break", "continue", "return", "as",
        "true", "false", "self", "Self", "async", "await", "trait", "where", "move", "match",
    ];
    let mut kw = Vec::new();
    for word in kws {
        kw.push(g.terminal(format!("keyword_{word}"), Regex::literal(word), false));
    }
    let (
        fn_kw,
        let_kw,
        mut_kw,
        pub_kw,
        struct_kw,
        enum_kw,
        impl_kw,
        use_kw,
        mod_kw,
        const_kw,
        static_kw,
        type_kw,
        if_kw,
        else_kw,
        while_kw,
        for_kw,
        in_kw,
        loop_kw,
        break_kw,
        continue_kw,
        return_kw,
        as_kw,
        true_kw,
        false_kw,
        self_kw,
        self_type_kw,
        async_kw,
        await_kw,
        trait_kw,
        where_kw,
        move_kw,
    ) = (
        kw[0], kw[1], kw[2], kw[3], kw[4], kw[5], kw[6], kw[7], kw[8], kw[9], kw[10], kw[11],
        kw[12], kw[13], kw[14], kw[15], kw[16], kw[17], kw[18], kw[19], kw[20], kw[21], kw[22],
        kw[23], kw[24], kw[25], kw[26], kw[27], kw[28], kw[29], kw[30],
    );
    let match_kw = kw[31];
    let ref_kw = g.terminal("keyword_ref", Regex::literal("ref"), false);
    tokens.push(ref_kw);
    let dyn_kw = g.terminal("keyword_dyn", Regex::literal("dyn"), false);
    tokens.push(dyn_kw);
    let macro_rules_kw = g.terminal("keyword_macro_rules", Regex::literal("macro_rules"), false);
    tokens.push(macro_rules_kw);
    let extern_kw = g.terminal("keyword_extern", Regex::literal("extern"), false);
    let crate_kw = g.terminal("keyword_crate", Regex::literal("crate"), false);
    tokens.extend([extern_kw, crate_kw]);
    let punct = [
        "{", "}", "(", ")", "[", "]", ";", ",", ":", "::", ".", "..", "->", "=", "+", "-", "*",
        "/", "%", "!", "&", "|", "^", "<", ">", "<=", ">=", "==", "!=", "&&", "||", "+=", "-=",
        "*=", "/=", "%=", "#", "?",
    ];
    let mut p = Vec::new();
    for s in punct {
        let t = g.terminal(s, Regex::literal(s), false);
        tokens.push(t);
        p.push(t);
    }
    let (
        lb,
        rb,
        lp,
        rp,
        ls,
        rs,
        semi,
        comma,
        colon,
        path_sep,
        dot,
        range,
        arrow,
        eq,
        plus,
        minus,
        star,
        slash,
        percent,
        bang,
        amp,
        pipe,
        caret,
        lt,
        gt,
        le,
        ge,
        eqeq,
        ne,
        andand,
        oror,
        add_eq,
        sub_eq,
        mul_eq,
        div_eq,
        rem_eq,
        hash,
        question,
    ) = (
        p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7], p[8], p[9], p[10], p[11], p[12], p[13],
        p[14], p[15], p[16], p[17], p[18], p[19], p[20], p[21], p[22], p[23], p[24], p[25], p[26],
        p[27], p[28], p[29], p[30], p[31], p[32], p[33], p[34], p[35], p[36], p[37],
    );
    let ident = identifier();
    let inclusive_range = g.terminal("punct_..=", Regex::literal("..="), false);
    tokens.push(inclusive_range);
    let at = g.terminal("@", Regex::literal("@"), false);
    tokens.push(at);
    let identifier = g.terminal("identifier", ident.clone(), true);
    let integer = g.terminal("integer", integer_pattern(), true);
    let float = g.terminal("float", float_pattern(), true);
    let raw_string = raw_quoted("r", 255);
    let raw_byte_string = raw_quoted("br", 127);
    let letter = Regex::choice([Regex::range(b'a', b'z'), Regex::range(b'A', b'Z')]);
    let part = Regex::choice([letter.clone(), Regex::range(b'0', b'9'), Regex::byte(b'_')]);
    let raw_suffix = Regex::sequence([
        Regex::choice([letter, Regex::sequence([Regex::byte(b'_'), part.clone()])]),
        part.zero_or_more(),
    ])
    .optional();
    let string = g.terminal(
        "string",
        Regex::choice([
            quoted(b'"', true, 256, true),
            Regex::sequence([raw_string.clone(), raw_suffix.clone()]),
        ]),
        true,
    );
    let character = g.terminal("character", quoted(b'\'', false, 256, false), true);
    let byte_string = g.terminal(
        "byte_string",
        Regex::choice([
            Regex::sequence([Regex::byte(b'b'), quoted(b'"', true, 128, true)]),
            Regex::sequence([raw_byte_string.clone(), raw_suffix]),
        ]),
        true,
    );
    let byte_character = g.terminal(
        "byte_character",
        Regex::sequence([Regex::byte(b'b'), quoted(b'\'', false, 128, false)]),
        true,
    );
    // Keep this terminal outside every production, including macro token lists.
    // Longer valid suffixes win, but a lone underscore must cause a parse error.
    g.terminal(
        "invalid_raw_string_suffix",
        Regex::sequence([
            Regex::choice([raw_string, raw_byte_string]),
            Regex::byte(b'_'),
        ]),
        false,
    );
    let lifetime = g.terminal(
        "lifetime",
        Regex::sequence([
            Regex::literal("'"),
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
            ]),
        ]),
        true,
    );
    let dollar = g.terminal("$", Regex::literal("$"), false);
    let fat_arrow = g.terminal("=>", Regex::literal("=>"), false);
    tokens.extend([dollar, fat_arrow]);
    tokens.push(lifetime);
    for s in [
        identifier,
        integer,
        float,
        string,
        character,
        byte_string,
        byte_character,
    ] {
        tokens.push(s);
    }
    let bit_and_eq = g.terminal("&=", Regex::literal("&="), false);
    let bit_xor_eq = g.terminal("^=", Regex::literal("^="), false);
    let bit_or_eq = g.terminal("|=", Regex::literal("|="), false);
    tokens.extend([bit_and_eq, bit_xor_eq, bit_or_eq]);
    let inner_attribute_start = g.terminal("inner_attribute_start", Regex::literal("#!"), false);
    tokens.push(inner_attribute_start);
    g.skip("whitespace", Regex::bytes(b" \t\r\n").one_or_more());
    g.skip(
        "line_comment",
        Regex::sequence([
            Regex::literal("//"),
            Regex::Bytes(vec![(0, b'\n' - 1), (b'\n' + 1, 255)]).zero_or_more(),
        ]),
    );
    let not_star = Regex::Bytes(vec![(0, b'*' - 1), (b'*' + 1, 255)]);
    let not_slash = Regex::Bytes(vec![(0, b'/' - 1), (b'/' + 1, 255)]);
    let stars = Regex::byte(b'*').one_or_more();
    let block_body =
        Regex::choice([not_star, Regex::sequence([stars.clone(), not_slash])]).zero_or_more();
    g.skip(
        "block_comment",
        Regex::sequence([Regex::literal("/*"), block_body, stars, Regex::byte(b'/')]),
    );

    let document = g.nonterminal("source_file", true);
    let items = g.nonterminal("items", false);
    let item = g.nonterminal("item", false);
    let function = g.nonterminal("function_item", true);
    let visibility = g.nonterminal("visibility", false);
    let params = g.nonterminal("parameters", true);
    let param_list = g.nonterminal("parameter_list", false);
    let param = g.nonterminal("parameter", true);
    let parameter_attributes = g.nonterminal("parameter_attributes", true);
    let typed_receiver = g.nonterminal("typed_receiver", true);
    let pattern = g.nonterminal("pattern", true);
    let binding_pattern = g.nonterminal("binding_pattern", true);
    let reference_pattern = g.nonterminal("reference_pattern", true);
    let ref_binding_pattern = g.nonterminal("ref_binding_pattern", true);
    let match_pattern = g.nonterminal("match_pattern", true);
    let nested_pattern_alternatives = g.nonterminal("nested_pattern_alternatives", true);
    let struct_pattern = g.nonterminal("struct_pattern", true);
    let struct_pattern_fields = g.nonterminal("struct_pattern_fields", true);
    let struct_pattern_field_list = g.nonterminal("struct_pattern_field_list", false);
    let struct_pattern_field = g.nonterminal("struct_pattern_field", true);
    let struct_pattern_rest = g.nonterminal("struct_pattern_rest", true);
    let tuple_pattern = g.nonterminal("tuple_pattern", true);
    let tuple_struct_pattern = g.nonterminal("tuple_struct_pattern", true);
    let tuple_struct_rest = g.nonterminal("tuple_struct_rest", true);
    let tuple_pattern_tail = g.nonterminal("tuple_pattern_tail", false);
    let pattern_list = g.nonterminal("pattern_list", false);
    let slice_pattern = g.nonterminal("slice_pattern", true);
    let closure_params = g.nonterminal("closure_parameters", true);
    let ty = g.nonterminal("type", true);
    let ty_no_bounds = g.nonterminal("type_no_bounds", true);
    let grouped_type = g.nonterminal("grouped_type", true);
    let grouped_dynamic_type = g.nonterminal("grouped_dynamic_type", true);
    let long_tuple_type = g.nonterminal("long_tuple_type", true);
    let long_tuple_elements = g.nonterminal("long_tuple_type_elements", false);
    let array_length = g.nonterminal("array_length", true);
    let macro_type = g.nonterminal("macro_type", true);
    let cast_type = g.nonterminal("cast_type", true);
    let path = g.nonterminal("path", true);
    let crate_identifier = g.nonterminal("crate_identifier", true);
    let block = g.nonterminal("block", true);
    let stmts = g.nonterminal("statements", false);
    let stmt = g.nonterminal("statement", false);
    let empty_statement = g.nonterminal("empty_statement", true);
    let attributed_stmt = g.nonterminal("attributed_statement", true);
    let statement_attributes = g.nonterminal("statement_attributes", false);
    let local = g.nonterminal("let_statement", true);
    let local_initializer = g.nonterminal("local_initializer", true);
    let block_initializer = g.nonterminal("block_initializer", true);
    let expr = g.nonterminal("expression", true);
    let assign = g.nonterminal("assignment_expression", true);
    let logic_or = g.nonterminal("logical_or_expression", true);
    let logic_and = g.nonterminal("logical_and_expression", true);
    let compare = g.nonterminal("comparison_expression", true);
    let comparable = g.nonterminal("nonrange_comparison_expression", true);
    let full_range = g.nonterminal("full_range_expression", true);
    let prefix_range = g.nonterminal("prefix_range_expression", true);
    let bit_or = g.nonterminal("bitwise_or_expression", true);
    let bit_xor = g.nonterminal("bitwise_xor_expression", true);
    let bit_and = g.nonterminal("bitwise_and_expression", true);
    let additive = g.nonterminal("additive_expression", true);
    let multiplicative = g.nonterminal("multiplicative_expression", true);
    let cast = g.nonterminal("cast_expression", true);
    let unary = g.nonterminal("unary_expression", true);
    let postfix = g.nonterminal("postfix_expression", true);
    let primary = g.nonterminal("primary_expression", true);
    let statement_expr = g.nonterminal("statement_expression", true);
    let statement_assign = g.nonterminal("statement_assignment_expression", true);
    let statement_or = g.nonterminal("statement_logical_or_expression", true);
    let statement_and = g.nonterminal("statement_logical_and_expression", true);
    let statement_compare = g.nonterminal("statement_comparison_expression", true);
    let statement_comparable = g.nonterminal("statement_nonrange_comparison_expression", true);
    let statement_prefix_range = g.nonterminal("statement_prefix_range_expression", true);
    let statement_bit_or = g.nonterminal("statement_bitwise_or_expression", true);
    let statement_bit_xor = g.nonterminal("statement_bitwise_xor_expression", true);
    let statement_bit_and = g.nonterminal("statement_bitwise_and_expression", true);
    let statement_add = g.nonterminal("statement_additive_expression", true);
    let statement_mul = g.nonterminal("statement_multiplicative_expression", true);
    let statement_cast = g.nonterminal("statement_cast_expression", true);
    let statement_unary = g.nonterminal("statement_unary_expression", true);
    let statement_postfix = g.nonterminal("statement_postfix_expression", true);
    let statement_primary = g.nonterminal("statement_primary_expression", true);
    let bare_match_expr = g.nonterminal("bare_match_expression", true);
    let bare_match_assign = g.nonterminal("bare_match_assignment_expression", true);
    let bare_match_or = g.nonterminal("bare_match_logical_or_expression", true);
    let bare_match_and = g.nonterminal("bare_match_logical_and_expression", true);
    let bare_match_compare = g.nonterminal("bare_match_comparison_expression", true);
    let bare_match_bit_or = g.nonterminal("bare_match_bitwise_or_expression", true);
    let bare_match_bit_xor = g.nonterminal("bare_match_bitwise_xor_expression", true);
    let bare_match_bit_and = g.nonterminal("bare_match_bitwise_and_expression", true);
    let bare_match_add = g.nonterminal("bare_match_additive_expression", true);
    let bare_match_mul = g.nonterminal("bare_match_multiplicative_expression", true);
    let bare_match_cast = g.nonterminal("bare_match_cast_expression", true);
    let bare_match_unary = g.nonterminal("bare_match_unary_expression", true);
    let bare_match_postfix = g.nonterminal("bare_match_postfix_expression", true);
    let bare_match_primary = g.nonterminal("bare_match_primary_expression", true);
    let condition_expr = g.nonterminal("condition_expression", true);
    let condition_assign = g.nonterminal("condition_assignment_expression", true);
    let condition_or = g.nonterminal("condition_logical_or_expression", true);
    let condition_and = g.nonterminal("condition_logical_and_expression", true);
    let condition_compare = g.nonterminal("condition_comparison_expression", true);
    let condition_comparable = g.nonterminal("condition_nonrange_comparison_expression", true);
    let condition_prefix_range = g.nonterminal("condition_prefix_range_expression", true);
    let condition_bit_or = g.nonterminal("condition_bitwise_or_expression", true);
    let condition_bit_xor = g.nonterminal("condition_bitwise_xor_expression", true);
    let condition_bit_and = g.nonterminal("condition_bitwise_and_expression", true);
    let condition_add = g.nonterminal("condition_additive_expression", true);
    let condition_mul = g.nonterminal("condition_multiplicative_expression", true);
    let condition_cast = g.nonterminal("condition_cast_expression", true);
    let condition_unary = g.nonterminal("condition_unary_expression", true);
    let condition_postfix = g.nonterminal("condition_postfix_expression", true);
    let condition_primary = g.nonterminal("condition_primary_expression", true);
    let condition_closure = g.nonterminal("condition_closure_expression", true);
    let [
        comparable_tail,
        bit_or_tail,
        bit_xor_tail,
        bit_and_tail,
        add_tail,
        mul_tail,
        cast_tail,
    ] = [
        "nonrange_comparison_expression_trailing_cast",
        "bitwise_or_expression_trailing_cast",
        "bitwise_xor_expression_trailing_cast",
        "bitwise_and_expression_trailing_cast",
        "additive_expression_trailing_cast",
        "multiplicative_expression_trailing_cast",
        "cast_expression_trailing_cast",
    ]
    .map(|name| g.nonterminal(name, true));
    let [
        condition_comparable_tail,
        condition_bit_or_tail,
        condition_bit_xor_tail,
        condition_bit_and_tail,
        condition_add_tail,
        condition_mul_tail,
        condition_cast_tail,
    ] = [
        "condition_nonrange_comparison_expression_trailing_cast",
        "condition_bitwise_or_expression_trailing_cast",
        "condition_bitwise_xor_expression_trailing_cast",
        "condition_bitwise_and_expression_trailing_cast",
        "condition_additive_expression_trailing_cast",
        "condition_multiplicative_expression_trailing_cast",
        "condition_cast_expression_trailing_cast",
    ]
    .map(|name| g.nonterminal(name, true));
    let [
        statement_comparable_tail,
        statement_bit_or_tail,
        statement_bit_xor_tail,
        statement_bit_and_tail,
        statement_add_tail,
        statement_mul_tail,
        statement_cast_tail,
    ] = [
        "statement_nonrange_comparison_expression_trailing_cast",
        "statement_bitwise_or_expression_trailing_cast",
        "statement_bitwise_xor_expression_trailing_cast",
        "statement_bitwise_and_expression_trailing_cast",
        "statement_additive_expression_trailing_cast",
        "statement_multiplicative_expression_trailing_cast",
        "statement_cast_expression_trailing_cast",
    ]
    .map(|name| g.nonterminal(name, true));
    let struct_expr = g.nonterminal("struct_expression", true);
    let struct_expr_fields = g.nonterminal("struct_expression_fields", true);
    let struct_expr_field_list = g.nonterminal("struct_expression_field_list", false);
    let struct_expr_field = g.nonterminal("struct_expression_field", true);
    let struct_expr_field_attributes = g.nonterminal("struct_expression_field_attributes", false);
    let struct_update = g.nonterminal("struct_update", true);
    let tuple_expr = g.nonterminal("tuple_expression", true);
    let tuple_expr_tail = g.nonterminal("tuple_expression_tail", false);
    let tuple_expr_elements = g.nonterminal("tuple_expression_elements", false);
    let function_type = g.nonterminal("function_pointer_type", true);
    let function_type_params = g.nonterminal("function_type_parameters", true);
    let function_type_list = g.nonterminal("function_type_parameter_list", false);
    let callable_bound = g.nonterminal("callable_trait_bound", true);
    let dynamic_trait_object = g.nonterminal("dynamic_trait_object_type", true);
    let higher_ranked_bound = g.nonterminal("higher_ranked_trait_bound", true);
    let higher_ranked_reference_type = g.nonterminal("higher_ranked_reference_type", true);
    let macro_item = g.nonterminal("macro_invocation_item", true);
    let args = g.nonterminal("arguments", true);
    let arg_list = g.nonterminal("argument_list", false);
    let block_argument = g.nonterminal("block_argument", true);
    let tail = g.nonterminal("block_tail", false);
    let tail_return = g.nonterminal("block_tail_return_expression", true);
    let tail_break = g.nonterminal("block_tail_break_expression", true);
    let continuation = g.nonterminal("block_continuation", false);
    let bare_match_continuation = g.nonterminal("bare_match_continuation", false);
    let nonempty_statement = g.nonterminal("nonempty_statement", false);
    let if_expr = g.nonterminal("if_expression", true);
    let if_statement = g.nonterminal("if_statement", true);
    let loop_expr = g.nonterminal("loop_expression", true);
    let while_expr = g.nonterminal("while_expression", true);
    let for_expr = g.nonterminal("for_expression", true);
    let match_expr = g.nonterminal("match_expression", true);
    let match_arms = g.nonterminal("match_arms", false);
    let match_arm_list = g.nonterminal("match_arm_list", false);
    let match_arm = g.nonterminal("match_arm", true);
    let struct_item = g.nonterminal("struct_item", true);
    let trait_item = g.nonterminal("trait_item", true);
    let trait_members = g.nonterminal("trait_members", false);
    let trait_member = g.nonterminal("trait_member", true);
    let associated_type = g.nonterminal("associated_type", true);
    let associated_constant = g.nonterminal("associated_constant", true);
    let trait_method = g.nonterminal("trait_method", true);
    let where_clause = g.nonterminal("where_clause", false);
    let where_predicates = g.nonterminal("where_predicates", false);
    let where_predicate = g.nonterminal("where_predicate", true);
    let fields = g.nonterminal("fields", false);
    let field = g.nonterminal("field", true);
    let enum_item = g.nonterminal("enum_item", true);
    let variants = g.nonterminal("variants", false);
    let variant = g.nonterminal("variant", true);
    let variant_attributes = g.nonterminal("variant_attributes", false);
    let impl_item = g.nonterminal("impl_item", true);
    let use_item = g.nonterminal("use_item", true);
    let extern_crate_item = g.nonterminal("extern_crate_item", true);
    let extern_crate_name = g.nonterminal("extern_crate_name", true);
    let use_tree = g.nonterminal("use_tree", true);
    let use_tree_list = g.nonterminal("use_tree_list", false);
    let alias_item = g.nonterminal("type_alias", true);
    let const_item = g.nonterminal("const_item", true);
    let static_item = g.nonterminal("static_item", true);
    let const_function = g.nonterminal("const_function", true);
    let outer_attributes = g.nonterminal("outer_attributes", false);
    let outer_attribute = g.nonterminal("outer_attribute", true);
    let meta_item = g.nonterminal("meta_item", true);
    let meta_items = g.nonterminal("meta_items", false);
    let module_item = g.nonterminal("module_item", true);
    let type_path = g.nonterminal("type_path", true);
    let qualified_type = g.nonterminal("qualified_type", true);
    let qualified_expression = g.nonterminal("qualified_expression", true);
    let type_path_segment = g.nonterminal("type_path_segment", false);
    let type_arguments = g.nonterminal("type_arguments", true);
    let type_argument_list = g.nonterminal("type_argument_list", false);
    let type_argument = g.nonterminal("type_argument", true);
    let generic_param_list = g.nonterminal("generic_parameter_list", false);
    let generic_param = g.nonterminal("generic_parameter", true);
    let const_generic_param = g.nonterminal("const_generic_parameter", true);
    let bounds = g.nonterminal("type_bounds", true);
    let tuple_fields = g.nonterminal("tuple_fields", true);
    let tuple_field_list = g.nonterminal("tuple_field_list", false);
    let tuple_field = g.nonterminal("tuple_field", true);
    let inner_attribute = g.nonterminal("inner_attribute", true);
    let closure = g.nonterminal("closure_expression", true);
    let async_block = g.nonterminal("async_block_expression", true);
    let macro_group = g.nonterminal("macro_token_group", true);
    let nonbrace_macro_group = g.nonterminal("nonbrace_macro_token_group", true);
    let brace_macro_group = g.nonterminal("brace_macro_token_group", true);
    let macro_tokens = g.nonterminal("macro_token_contents", false);
    let macro_token = g.nonterminal("macro_token_tree", true);
    let macro_rules_definition = g.nonterminal("macro_rules_definition", true);
    let macro_rules_arms = g.nonterminal("macro_rules_arms", false);
    let macro_rules_tail = g.nonterminal("macro_rules_tail", false);
    let macro_rule = g.nonterminal("macro_rule", true);
    let macro_matcher = g.nonterminal("macro_matcher", true);
    let macro_matcher_tokens = g.nonterminal("macro_matcher_tokens", false);
    let macro_matcher_nonempty = g.nonterminal("macro_matcher_nonempty", false);
    let macro_matcher_token = g.nonterminal("macro_matcher_token", true);
    let macro_metavariable = g.nonterminal("macro_metavariable", true);
    let macro_matcher_repetition = g.nonterminal("macro_matcher_repetition", true);
    let macro_transcriber = g.nonterminal("macro_transcriber", true);
    let macro_transcriber_tokens = g.nonterminal("macro_transcriber_tokens", false);
    let macro_transcriber_token = g.nonterminal("macro_transcriber_token", true);
    let macro_substitution = g.nonterminal("macro_substitution", true);
    let macro_transcriber_repetition = g.nonterminal("macro_transcriber_repetition", true);

    g.production(document, [items]);
    g.production(items, []);
    g.production(items, [items, item]);
    g.production(item, [outer_attributes, function]);
    g.production(item, [outer_attributes, struct_item]);
    g.production(item, [outer_attributes, enum_item]);
    g.production(item, [outer_attributes, impl_item]);
    g.production(item, [outer_attributes, trait_item]);
    g.production(item, [outer_attributes, use_item]);
    g.production(item, [outer_attributes, extern_crate_item]);
    g.production(item, [outer_attributes, alias_item]);
    g.production(item, [outer_attributes, const_item]);
    g.production(item, [outer_attributes, static_item]);
    g.production(item, [outer_attributes, module_item]);
    g.production(item, [outer_attributes, macro_item]);
    g.production(item, [outer_attributes, macro_rules_definition]);
    g.production(
        macro_rules_definition,
        [macro_rules_kw, bang, identifier, lb, macro_rules_arms, rb],
    );
    g.production(macro_rules_arms, [macro_rule, macro_rules_tail]);
    g.production(macro_rules_tail, []);
    g.production(macro_rules_tail, [semi]);
    g.production(macro_rules_tail, [semi, macro_rules_arms]);
    g.production(macro_rule, [macro_matcher, fat_arrow, macro_transcriber]);
    g.production(macro_item, [path, bang, lp, macro_tokens, rp, semi]);
    g.production(macro_item, [path, bang, ls, macro_tokens, rs, semi]);
    g.production(macro_item, [path, bang, lb, macro_tokens, rb]);
    g.production(macro_item, [path, bang, lb, macro_tokens, rb, semi]);
    g.production(module_item, [visibility, mod_kw, identifier, semi]);
    g.production(module_item, [visibility, mod_kw, identifier, lb, items, rb]);
    g.production(
        extern_crate_item,
        [visibility, extern_kw, crate_kw, extern_crate_name, semi],
    );
    g.production(
        extern_crate_item,
        [
            visibility,
            extern_kw,
            crate_kw,
            extern_crate_name,
            as_kw,
            identifier,
            semi,
        ],
    );
    g.production(extern_crate_name, [identifier]);
    g.production(extern_crate_name, [self_kw]);
    g.production(outer_attributes, []);
    g.production(outer_attributes, [outer_attributes, outer_attribute]);
    g.production(outer_attributes, [outer_attributes, inner_attribute]);
    g.production(outer_attribute, [hash, ls, meta_item, rs]);
    g.production(inner_attribute, [hash, bang, ls, meta_item, rs]);
    g.production(meta_item, [path]);
    g.production(meta_item, [string]);
    g.production(meta_item, [float]);
    g.production(meta_item, [path, eq, string]);
    g.production(meta_item, [path, eq, integer]);
    g.production(meta_item, [path, eq, float]);
    for value in [true_kw, false_kw] {
        g.production(meta_item, [path, eq, value]);
    }
    g.production(meta_item, [path, eq, path]);
    g.production(meta_item, [path, eq, lp, rp]);
    g.production(meta_item, [path, eq, path, bang, macro_group]);
    g.production(meta_item, [path, lp, rp]);
    g.production(meta_item, [path, lp, meta_items, rp]);
    g.production(meta_items, [meta_item]);
    g.production(meta_items, [meta_items, comma, meta_item]);
    g.production(meta_items, [meta_items, comma]);
    g.production(visibility, []);
    g.production(visibility, [pub_kw]);
    g.production(visibility, [pub_kw, lp, path, rp]);
    g.production(
        function,
        [
            visibility, fn_kw, identifier, lp, params, rp, arrow, ty, block,
        ],
    );
    g.production(
        function,
        [
            visibility, async_kw, fn_kw, identifier, lp, params, rp, arrow, ty, block,
        ],
    );
    g.production(
        function,
        [visibility, fn_kw, identifier, lp, params, rp, block],
    );
    g.production(
        function,
        [
            visibility,
            fn_kw,
            identifier,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            where_clause,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            async_kw,
            fn_kw,
            identifier,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            where_clause,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility, async_kw, fn_kw, identifier, lp, params, rp, block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            fn_kw,
            identifier,
            lp,
            params,
            rp,
            where_clause,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            block,
        ],
    );
    g.production(
        function,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            block,
        ],
    );
    g.production(params, []);
    g.production(params, [param_list]);
    g.production(param_list, [param]);
    g.production(param_list, [param_list, comma, param]);
    g.production(param_list, [param_list, comma]);
    g.production(parameter_attributes, [outer_attribute]);
    g.production(param, [parameter_attributes, param]);
    g.production(param, [pattern, colon, ty]);
    g.production(param, [typed_receiver]);
    g.production(typed_receiver, [mut_kw, self_kw, colon, ty]);
    g.production(param, [self_kw]);
    g.production(param, [mut_kw, self_kw]);
    g.production(param, [amp, self_kw]);
    g.production(param, [amp, mut_kw, self_kw]);
    g.production(param, [amp, lifetime, self_kw]);
    g.production(param, [amp, lifetime, mut_kw, self_kw]);
    for context in [ty, ty_no_bounds] {
        g.production(context, [bang]);
        g.production(context, [type_path]);
        g.production(context, [qualified_type]);
        g.production(context, [function_type]);
        g.production(context, [macro_type]);
        g.production(context, [grouped_type]);
        g.production(context, [long_tuple_type]);
        g.production(context, [amp, context]);
        g.production(context, [amp, lifetime, context]);
        g.production(context, [amp, lifetime, mut_kw, context]);
        g.production(context, [amp, mut_kw, context]);
        g.production(context, [star, context]);
        g.production(context, [star, const_kw, context]);
        g.production(context, [star, mut_kw, context]);
        g.production(context, [ls, ty, rs]);
        g.production(context, [ls, ty, semi, integer, rs]);
        g.production(context, [ls, ty, semi, array_length, rs]);
        g.production(context, [lp, rp]);
        g.production(context, [lp, ty, comma, rp]);
        g.production(context, [lp, ty, comma, ty, rp]);
        g.production(context, [lp, ty, comma, ty, comma, rp]);
        g.production(context, [lp, ty, comma, ty, comma, ty, rp]);
        g.production(context, [lp, ty, comma, ty, comma, ty, comma, rp]);
    }
    g.production(
        long_tuple_type,
        [lp, ty, comma, ty, comma, ty, comma, long_tuple_elements, rp],
    );
    g.production(
        long_tuple_type,
        [
            lp,
            ty,
            comma,
            ty,
            comma,
            ty,
            comma,
            long_tuple_elements,
            comma,
            rp,
        ],
    );
    g.production(long_tuple_elements, [ty]);
    g.production(long_tuple_elements, [long_tuple_elements, comma, ty]);
    g.production(grouped_type, [lp, grouped_dynamic_type, rp]);
    g.production(grouped_dynamic_type, [dynamic_trait_object]);
    g.production(array_length, [identifier]);
    g.production(macro_type, [type_path, bang, macro_group]);
    g.production(cast_type, [type_path]);
    g.production(function_type, [fn_kw, lp, function_type_params, rp]);
    g.production(
        function_type,
        [fn_kw, lp, function_type_params, rp, arrow, ty_no_bounds],
    );
    g.production(function_type_params, []);
    g.production(function_type_params, [function_type_list]);
    g.production(function_type_params, [function_type_list, comma]);
    g.production(function_type_list, [ty]);
    g.production(function_type_list, [function_type_list, comma, ty]);
    g.production(ty, [impl_kw, bounds]);
    g.production(ty, [dynamic_trait_object]);
    g.production(dynamic_trait_object, [dyn_kw, bounds]);
    g.production(type_path, [type_path_segment]);
    g.production(type_path, [type_path, path_sep, type_path_segment]);
    g.production(type_path_segment, [identifier]);
    g.production(type_path_segment, [identifier, type_arguments]);
    g.production(type_path_segment, [crate_identifier]);
    g.production(type_path_segment, [crate_identifier, type_arguments]);
    g.production(type_path_segment, [self_kw]);
    g.production(type_path_segment, [self_type_kw]);
    g.production(type_arguments, [lt, type_argument_list, gt]);
    g.production(type_argument, [ty]);
    g.production(type_argument, [lifetime]);
    g.production(type_argument, [identifier, eq, ty]);
    g.production(type_argument_list, [type_argument]);
    g.production(
        type_argument_list,
        [type_argument_list, comma, type_argument],
    );
    g.production(type_argument_list, [type_argument_list, comma]);
    g.production(generic_param_list, [generic_param]);
    g.production(
        generic_param_list,
        [generic_param_list, comma, generic_param],
    );
    g.production(generic_param_list, [generic_param_list, comma]);
    g.production(generic_param, [identifier]);
    g.production(generic_param, [identifier, colon, bounds]);
    g.production(generic_param, [identifier, eq, ty]);
    g.production(generic_param, [identifier, colon, bounds, eq, ty]);
    g.production(generic_param, [lifetime]);
    g.production(generic_param, [lifetime, colon, bounds]);
    g.production(generic_param, [const_generic_param]);
    g.production(const_generic_param, [const_kw, identifier, colon, ty]);
    g.production(bounds, [type_path]);
    g.production(bounds, [callable_bound]);
    g.production(bounds, [higher_ranked_bound]);
    g.production(callable_bound, [type_path, lp, function_type_params, rp]);
    g.production(
        callable_bound,
        [type_path, lp, function_type_params, rp, arrow, ty_no_bounds],
    );
    g.production(
        higher_ranked_bound,
        [for_kw, lt, lifetime, gt, callable_bound],
    );
    g.production(higher_ranked_bound, [for_kw, lt, lifetime, gt, type_path]);
    g.production(bounds, [lifetime]);
    g.production(bounds, [bounds, plus, type_path]);
    g.production(bounds, [bounds, plus, callable_bound]);
    g.production(bounds, [bounds, plus, lifetime]);
    g.production(bounds, [bounds, plus, higher_ranked_bound]);
    g.production(path, [identifier]);
    g.production(crate_identifier, [crate_kw]);
    g.production(path, [crate_identifier]);
    g.production(path, [self_kw]);
    g.production(path, [path, path_sep, identifier]);
    g.production(path, [path, path_sep, crate_identifier]);
    g.production(path, [path, path_sep, type_arguments]);
    g.production(path, [self_type_kw]);
    g.production(block, [lb, stmts, tail, rb]);
    g.production(tail, []);
    g.production(tail, [statement_expr]);
    g.production(tail, [statement_attributes, statement_expr]);
    g.production(tail, [bare_match_expr, bare_match_continuation]);
    g.production(
        tail,
        [
            statement_attributes,
            bare_match_expr,
            bare_match_continuation,
        ],
    );
    g.production(tail, [tail_return]);
    g.production(tail, [tail_break]);
    g.production(tail_return, [return_kw, expr]);
    g.production(tail_break, [break_kw, expr]);
    for control in [if_expr, if_statement, while_expr, for_expr, loop_expr] {
        g.production(tail, [control, continuation]);
    }
    g.production(continuation, [tail]);
    g.production(continuation, [stmt, continuation]);
    g.production(bare_match_continuation, [tail]);
    g.production(bare_match_continuation, [nonempty_statement, continuation]);
    g.production(stmts, []);
    g.production(stmts, [stmts, stmt]);
    g.production(stmt, [empty_statement]);
    g.production(empty_statement, [semi]);
    g.production(stmt, [local, semi]);
    g.production(stmt, [attributed_stmt]);
    g.production(stmt, [struct_item]);
    g.production(stmt, [impl_item]);
    g.production(stmt, [use_item]);
    g.production(stmt, [const_item]);
    g.production(stmt, [statement_attributes, const_item]);
    g.production(stmt, [static_item]);
    g.production(stmt, [statement_attributes, static_item]);
    g.production(stmt, [macro_rules_definition]);
    let block_function = g.nonterminal("block_function_item", true);
    g.production(stmt, [block_function]);
    g.production(block_function, [fn_kw, identifier, lp, params, rp, block]);
    g.production(
        block_function,
        [fn_kw, identifier, lp, params, rp, where_clause, block],
    );
    g.production(
        block_function,
        [async_kw, fn_kw, identifier, lp, params, rp, block],
    );
    g.production(
        block_function,
        [
            async_kw, fn_kw, identifier, lp, params, rp, arrow, ty, block,
        ],
    );
    g.production(
        block_function,
        [
            async_kw,
            fn_kw,
            identifier,
            lp,
            params,
            rp,
            where_clause,
            block,
        ],
    );
    g.production(
        block_function,
        [fn_kw, identifier, lp, params, rp, arrow, ty, block],
    );
    g.production(
        block_function,
        [
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            block,
        ],
    );
    g.production(
        block_function,
        [
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            block,
        ],
    );
    g.production(
        block_function,
        [
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            where_clause,
            block,
        ],
    );
    g.production(
        block_function,
        [
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            block,
        ],
    );
    g.production(
        block_function,
        [
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            block,
        ],
    );
    g.production(
        block_function,
        [
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            block,
        ],
    );
    g.production(
        block_function,
        [
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            where_clause,
            block,
        ],
    );
    g.production(
        block_function,
        [
            async_kw,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            block,
        ],
    );
    g.production(attributed_stmt, [statement_attributes, local, semi]);
    g.production(attributed_stmt, [statement_attributes, struct_item]);
    g.production(attributed_stmt, [statement_attributes, impl_item]);
    g.production(attributed_stmt, [statement_attributes, block_function]);
    g.production(attributed_stmt, [statement_attributes, if_statement]);
    g.production(
        attributed_stmt,
        [statement_attributes, statement_expr, semi],
    );
    g.production(
        attributed_stmt,
        [statement_attributes, bare_match_expr, semi],
    );
    g.production(attributed_stmt, [statement_attributes, return_kw, semi]);
    g.production(
        attributed_stmt,
        [statement_attributes, return_kw, expr, semi],
    );
    g.production(statement_attributes, [outer_attribute]);
    g.production(
        statement_attributes,
        [statement_attributes, outer_attribute],
    );
    g.production(stmt, [statement_expr, semi]);
    g.production(stmt, [bare_match_expr, semi]);
    g.production(stmt, [return_kw, semi]);
    g.production(stmt, [return_kw, expr, semi]);
    g.production(stmt, [break_kw, semi]);
    g.production(stmt, [break_kw, expr, semi]);
    g.production(stmt, [continue_kw, semi]);
    g.production(local_initializer, [expr]);
    g.production(local_initializer, [if_expr]);
    g.production(block_initializer, [block]);
    g.production(local, [let_kw, pattern]);
    g.production(local, [let_kw, pattern, colon, ty]);
    g.production(local, [let_kw, pattern, eq, local_initializer]);
    g.production(local, [let_kw, pattern, colon, ty, eq, local_initializer]);
    g.production(local, [let_kw, pattern, eq, block_initializer]);
    g.production(local, [let_kw, pattern, colon, ty, eq, block_initializer]);
    g.production(
        local,
        [let_kw, pattern, eq, local_initializer, else_kw, block],
    );
    g.production(
        local,
        [
            let_kw,
            pattern,
            colon,
            ty,
            eq,
            local_initializer,
            else_kw,
            block,
        ],
    );
    g.production(pattern, [path]);
    g.production(pattern, [mut_kw, identifier]);
    g.production(pattern, [tuple_pattern]);
    g.production(pattern, [slice_pattern]);
    g.production(pattern, [tuple_struct_pattern]);
    g.production(pattern, [struct_pattern]);
    g.production(pattern, [binding_pattern]);
    g.production(pattern, [reference_pattern]);
    g.production(pattern, [ref_binding_pattern]);
    g.production(pattern, [integer]);
    g.production(pattern, [string]);
    g.production(pattern, [character]);
    g.production(pattern, [byte_string]);
    g.production(pattern, [byte_character]);
    g.production(pattern, [true_kw]);
    g.production(pattern, [false_kw]);
    g.production(reference_pattern, [amp, pattern]);
    g.production(ref_binding_pattern, [ref_kw, identifier]);
    g.production(ref_binding_pattern, [ref_kw, mut_kw, identifier]);
    g.production(binding_pattern, [identifier, at, pattern]);
    g.production(binding_pattern, [mut_kw, identifier, at, pattern]);
    g.production(match_pattern, [path]);
    g.production(match_pattern, [tuple_pattern]);
    g.production(match_pattern, [tuple_struct_pattern]);
    g.production(match_pattern, [integer]);
    g.production(match_pattern, [string]);
    g.production(match_pattern, [character]);
    g.production(match_pattern, [byte_string]);
    g.production(match_pattern, [byte_character]);
    g.production(match_pattern, [true_kw]);
    g.production(match_pattern, [false_kw]);
    g.production(match_pattern, [struct_pattern]);
    g.production(match_pattern, [binding_pattern]);
    g.production(match_pattern, [ref_binding_pattern]);
    // Require a pipe so plain patterns retain their original productions.
    // Each operand excludes top-level alternatives, including after `@` and `&`.
    g.production(nested_pattern_alternatives, [pattern, pipe, pattern]);
    g.production(nested_pattern_alternatives, [pipe, pattern]);
    g.production(
        nested_pattern_alternatives,
        [nested_pattern_alternatives, pipe, pattern],
    );
    g.production(tuple_struct_pattern, [path, lp, tuple_pattern_tail, rp]);
    g.production(tuple_struct_pattern, [path, lp, tuple_struct_rest, rp]);
    g.production(tuple_struct_rest, [range]);
    g.production(tuple_pattern, [lp, rp]);
    g.production(tuple_pattern, [lp, pattern, comma, tuple_pattern_tail, rp]);
    g.production(
        tuple_pattern,
        [
            lp,
            nested_pattern_alternatives,
            comma,
            tuple_pattern_tail,
            rp,
        ],
    );
    g.production(tuple_pattern_tail, []);
    g.production(tuple_pattern_tail, [pattern_list]);
    g.production(tuple_pattern_tail, [pattern_list, comma]);
    g.production(pattern_list, [pattern]);
    g.production(pattern_list, [pattern_list, comma, pattern]);
    g.production(pattern_list, [nested_pattern_alternatives]);
    g.production(
        pattern_list,
        [pattern_list, comma, nested_pattern_alternatives],
    );
    g.production(slice_pattern, [ls, pattern_list, rs]);
    g.production(slice_pattern, [ls, pattern_list, comma, rs]);
    g.production(struct_pattern, [path, lb, struct_pattern_fields, rb]);
    g.production(struct_pattern_fields, []);
    g.production(struct_pattern_fields, [struct_pattern_field_list]);
    g.production(struct_pattern_fields, [struct_pattern_field_list, comma]);
    g.production(struct_pattern_fields, [struct_pattern_rest]);
    g.production(
        struct_pattern_fields,
        [struct_pattern_field_list, comma, struct_pattern_rest],
    );
    g.production(struct_pattern_field_list, [struct_pattern_field]);
    g.production(
        struct_pattern_field_list,
        [struct_pattern_field_list, comma, struct_pattern_field],
    );
    g.production(struct_pattern_field, [identifier]);
    g.production(struct_pattern_field, [mut_kw, identifier]);
    g.production(struct_pattern_field, [identifier, colon, match_pattern]);
    g.production(
        struct_pattern_field,
        [identifier, colon, nested_pattern_alternatives],
    );
    g.production(struct_pattern_rest, [range]);
    g.production(full_range, [range]);
    // A body brace must not become a struct literal in an unparenthesized condition.
    for (
        expression,
        assignment,
        or,
        and,
        comparison,
        operand,
        prefix_range_node,
        bitor,
        bitxor,
        bitand,
        add,
        mul,
        conversion,
        prefix,
        suffix,
        atom,
        lambda,
        operand_tail,
        bitor_tail,
        bitxor_tail,
        bitand_tail,
        additive_tail,
        multiplicative_tail,
        conversion_tail,
    ) in [
        (
            expr,
            assign,
            logic_or,
            logic_and,
            compare,
            comparable,
            prefix_range,
            bit_or,
            bit_xor,
            bit_and,
            additive,
            multiplicative,
            cast,
            unary,
            postfix,
            primary,
            closure,
            comparable_tail,
            bit_or_tail,
            bit_xor_tail,
            bit_and_tail,
            add_tail,
            mul_tail,
            cast_tail,
        ),
        (
            condition_expr,
            condition_assign,
            condition_or,
            condition_and,
            condition_compare,
            condition_comparable,
            condition_prefix_range,
            condition_bit_or,
            condition_bit_xor,
            condition_bit_and,
            condition_add,
            condition_mul,
            condition_cast,
            condition_unary,
            condition_postfix,
            condition_primary,
            condition_closure,
            condition_comparable_tail,
            condition_bit_or_tail,
            condition_bit_xor_tail,
            condition_bit_and_tail,
            condition_add_tail,
            condition_mul_tail,
            condition_cast_tail,
        ),
    ] {
        g.production(expression, [assignment]);
        g.production(assignment, [or]);
        g.production(assignment, [lambda]);
        for op in [eq, add_eq, sub_eq, bit_and_eq, bit_xor_eq, bit_or_eq] {
            g.production(assignment, [or, op, assignment]);
        }
        g.production(or, [and]);
        g.production(or, [or, oror, and]);
        g.production(and, [comparison]);
        g.production(and, [and, andand, comparison]);
        g.production(comparison, [operand]);
        g.production(comparison, [operand_tail]);
        g.production(operand, [bitor]);
        g.production(operand_tail, [bitor_tail]);
        g.production(comparison, [full_range]);
        g.production(comparison, [prefix_range_node]);
        for endpoint in [add, additive_tail] {
            g.production(prefix_range_node, [range, endpoint]);
            g.production(comparison, [endpoint, range]);
            for end in [add, additive_tail] {
                g.production(comparison, [endpoint, range, end]);
                g.production(comparison, [endpoint, inclusive_range, end]);
            }
        }
        // Only a non-cast right edge can precede a comparison `<`.
        for op in [lt, gt, le, ge, eqeq, ne] {
            g.production(operand, [operand, op, bitor]);
            g.production(operand_tail, [operand, op, bitor_tail]);
            if op != lt {
                g.production(operand, [operand_tail, op, bitor]);
                g.production(operand_tail, [operand_tail, op, bitor_tail]);
            }
        }
        // Keep every precedence level, classified by its right operand.
        for (normal, trailing, lower, lower_tail, ops) in [
            (bitor, bitor_tail, bitxor, bitxor_tail, vec![pipe]),
            (bitxor, bitxor_tail, bitand, bitand_tail, vec![caret]),
            (bitand, bitand_tail, add, additive_tail, vec![amp]),
            (
                add,
                additive_tail,
                mul,
                multiplicative_tail,
                vec![plus, minus],
            ),
            (
                mul,
                multiplicative_tail,
                conversion,
                conversion_tail,
                vec![star, slash, percent],
            ),
        ] {
            g.production(normal, [lower]);
            g.production(trailing, [lower_tail]);
            for op in ops {
                for left in [normal, trailing] {
                    g.production(normal, [left, op, lower]);
                    g.production(trailing, [left, op, lower_tail]);
                }
            }
        }
        g.production(conversion, [prefix]);
        g.production(conversion_tail, [prefix, as_kw, cast_type]);
        g.production(conversion_tail, [conversion_tail, as_kw, cast_type]);
        g.production(prefix, [suffix]);
        for op in [minus, bang, star, amp] {
            g.production(prefix, [op, prefix]);
        }
        g.production(prefix, [amp, mut_kw, prefix]);
        g.production(suffix, [atom]);
        g.production(suffix, [suffix, args]);
        g.production(
            suffix,
            [suffix, dot, identifier, path_sep, type_arguments, args],
        );
        g.production(suffix, [suffix, dot, identifier]);
        g.production(suffix, [suffix, dot, integer]);
        g.production(suffix, [suffix, dot, await_kw]);
        g.production(suffix, [suffix, question]);
        g.production(suffix, [suffix, ls, expr, rs]);
        g.production(atom, [path]);
        g.production(atom, [qualified_expression]);
        g.production(atom, [async_block]);
        g.production(atom, [path, bang, macro_group]);
        g.production(atom, [ls, rs]);
        g.production(atom, [ls, arg_list, rs]);
        for literal in [
            integer,
            float,
            string,
            character,
            byte_string,
            byte_character,
            true_kw,
            false_kw,
        ] {
            g.production(atom, [literal]);
        }
        g.production(atom, [lp, rp]);
        g.production(atom, [lp, expr, rp]);
        g.production(atom, [tuple_expr]);
        g.production(lambda, [pipe, closure_params, pipe, expression]);
        g.production(lambda, [move_kw, pipe, closure_params, pipe, expression]);
        g.production(lambda, [pipe, closure_params, pipe, block]);
        g.production(lambda, [move_kw, pipe, closure_params, pipe, block]);
        g.production(lambda, [pipe, closure_params, pipe, arrow, ty, block]);
        g.production(
            lambda,
            [move_kw, pipe, closure_params, pipe, arrow, ty, block],
        );
        g.production(lambda, [oror, expression]);
        g.production(lambda, [oror, block]);
        g.production(lambda, [oror, arrow, ty, block]);
        g.production(lambda, [move_kw, oror, expression]);
        g.production(lambda, [move_kw, oror, block]);
        g.production(lambda, [move_kw, oror, arrow, ty, block]);
    }
    g.production(primary, [struct_expr]);
    g.production(primary, [match_expr]);
    // Restrict only the left edge of a statement expression.
    g.production(statement_expr, [statement_assign]);
    g.production(statement_assign, [statement_or]);
    g.production(statement_assign, [closure]);
    for op in [eq, add_eq, sub_eq, bit_and_eq, bit_xor_eq, bit_or_eq] {
        g.production(statement_assign, [statement_or, op, assign]);
    }
    g.production(statement_or, [statement_and]);
    g.production(statement_or, [statement_or, oror, logic_and]);
    g.production(statement_and, [statement_compare]);
    g.production(statement_and, [statement_and, andand, compare]);
    g.production(statement_compare, [statement_comparable]);
    g.production(statement_compare, [statement_comparable_tail]);
    g.production(statement_comparable, [statement_bit_or]);
    g.production(statement_comparable_tail, [statement_bit_or_tail]);
    g.production(statement_compare, [full_range]);
    g.production(statement_compare, [statement_prefix_range]);
    g.production(statement_prefix_range, [range, additive]);
    g.production(statement_prefix_range, [range, add_tail]);
    for endpoint in [statement_add, statement_add_tail] {
        g.production(statement_compare, [endpoint, range]);
        for end in [additive, add_tail] {
            g.production(statement_compare, [endpoint, range, end]);
            g.production(statement_compare, [endpoint, inclusive_range, end]);
        }
    }
    for op in [lt, gt, le, ge, eqeq, ne] {
        g.production(statement_comparable, [statement_comparable, op, bit_or]);
        g.production(
            statement_comparable_tail,
            [statement_comparable, op, bit_or_tail],
        );
        if op != lt {
            g.production(
                statement_comparable,
                [statement_comparable_tail, op, bit_or],
            );
            g.production(
                statement_comparable_tail,
                [statement_comparable_tail, op, bit_or_tail],
            );
        }
    }
    for (normal, trailing, lower, lower_tail, right, right_tail, ops) in [
        (
            statement_bit_or,
            statement_bit_or_tail,
            statement_bit_xor,
            statement_bit_xor_tail,
            bit_xor,
            bit_xor_tail,
            vec![pipe],
        ),
        (
            statement_bit_xor,
            statement_bit_xor_tail,
            statement_bit_and,
            statement_bit_and_tail,
            bit_and,
            bit_and_tail,
            vec![caret],
        ),
        (
            statement_bit_and,
            statement_bit_and_tail,
            statement_add,
            statement_add_tail,
            additive,
            add_tail,
            vec![amp],
        ),
        (
            statement_add,
            statement_add_tail,
            statement_mul,
            statement_mul_tail,
            multiplicative,
            mul_tail,
            vec![plus, minus],
        ),
        (
            statement_mul,
            statement_mul_tail,
            statement_cast,
            statement_cast_tail,
            cast,
            cast_tail,
            vec![star, slash, percent],
        ),
    ] {
        g.production(normal, [lower]);
        g.production(trailing, [lower_tail]);
        for op in ops {
            for left in [normal, trailing] {
                g.production(normal, [left, op, right]);
                g.production(trailing, [left, op, right_tail]);
            }
        }
    }
    g.production(statement_cast, [statement_unary]);
    g.production(statement_cast_tail, [statement_unary, as_kw, cast_type]);
    g.production(statement_cast_tail, [statement_cast_tail, as_kw, cast_type]);
    g.production(statement_unary, [statement_postfix]);
    for op in [minus, bang, star, amp] {
        g.production(statement_unary, [op, unary]);
    }
    g.production(statement_unary, [amp, mut_kw, unary]);
    g.production(statement_postfix, [statement_primary]);
    // A bare match or brace macro ends before a following call or array expression.
    for base in [bare_match_postfix, statement_postfix] {
        g.production(
            statement_postfix,
            [base, dot, identifier, path_sep, type_arguments, args],
        );
        g.production(statement_postfix, [base, dot, identifier]);
        g.production(statement_postfix, [base, dot, integer]);
        g.production(statement_postfix, [base, dot, await_kw]);
        g.production(statement_postfix, [base, question]);
    }
    g.production(statement_postfix, [statement_postfix, args]);
    g.production(statement_postfix, [statement_postfix, ls, expr, rs]);
    g.production(statement_primary, [path]);
    g.production(statement_primary, [qualified_expression]);
    g.production(statement_primary, [async_block]);
    g.production(statement_primary, [path, bang, nonbrace_macro_group]);
    g.production(statement_primary, [ls, rs]);
    g.production(statement_primary, [ls, arg_list, rs]);
    for literal in [
        integer,
        float,
        string,
        character,
        byte_string,
        byte_character,
        true_kw,
        false_kw,
    ] {
        g.production(statement_primary, [literal]);
    }
    g.production(statement_primary, [lp, rp]);
    g.production(statement_primary, [lp, expr, rp]);
    g.production(statement_primary, [tuple_expr]);
    g.production(statement_primary, [struct_expr]);
    // Keep every expression wrapper when a bare match permits continuation.
    for (outer, inner) in [
        (bare_match_expr, bare_match_assign),
        (bare_match_assign, bare_match_or),
        (bare_match_or, bare_match_and),
        (bare_match_and, bare_match_compare),
        (bare_match_compare, bare_match_bit_or),
        (bare_match_bit_or, bare_match_bit_xor),
        (bare_match_bit_xor, bare_match_bit_and),
        (bare_match_bit_and, bare_match_add),
        (bare_match_add, bare_match_mul),
        (bare_match_mul, bare_match_cast),
        (bare_match_cast, bare_match_unary),
        (bare_match_unary, bare_match_postfix),
        (bare_match_postfix, bare_match_primary),
        (bare_match_primary, match_expr),
    ] {
        g.production(outer, [inner]);
    }
    g.production(bare_match_primary, [path, bang, brace_macro_group]);
    g.production(struct_expr, [path, lb, struct_expr_fields, rb]);
    g.production(struct_expr_fields, []);
    g.production(struct_expr_fields, [struct_expr_field_list]);
    g.production(struct_expr_fields, [struct_expr_field_list, comma]);
    g.production(struct_expr_fields, [struct_update]);
    g.production(
        struct_expr_fields,
        [struct_expr_field_list, comma, struct_update],
    );
    g.production(struct_expr_field_attributes, [outer_attribute]);
    g.production(
        struct_expr_field_attributes,
        [struct_expr_field_attributes, outer_attribute],
    );
    g.production(struct_expr_field_list, [struct_expr_field]);
    g.production(
        struct_expr_field_list,
        [struct_expr_field_list, comma, struct_expr_field],
    );
    g.production(struct_expr_field, [identifier]);
    g.production(struct_expr_field, [identifier, colon, expr]);
    g.production(struct_expr_field, [identifier, colon, if_expr]);
    g.production(
        struct_expr_field,
        [struct_expr_field_attributes, identifier],
    );
    g.production(
        struct_expr_field,
        [struct_expr_field_attributes, identifier, colon, expr],
    );
    g.production(
        struct_expr_field,
        [struct_expr_field_attributes, identifier, colon, if_expr],
    );
    g.production(struct_update, [range, expr]);
    g.production(tuple_expr, [lp, expr, comma, tuple_expr_tail, rp]);
    g.production(tuple_expr_tail, []);
    g.production(tuple_expr_tail, [tuple_expr_elements]);
    g.production(tuple_expr_tail, [tuple_expr_elements, comma]);
    g.production(tuple_expr_elements, [expr]);
    g.production(tuple_expr_elements, [tuple_expr_elements, comma, expr]);
    g.production(closure_params, [pattern]);
    g.production(closure_params, [pattern, colon, ty]);
    g.production(closure_params, [closure_params, comma, pattern]);
    g.production(closure_params, [closure_params, comma, pattern, colon, ty]);
    g.production(async_block, [async_kw, block]);
    g.production(async_block, [async_kw, move_kw, block]);
    g.production(macro_group, [lp, macro_tokens, rp]);
    g.production(macro_group, [lb, macro_tokens, rb]);
    g.production(macro_group, [ls, macro_tokens, rs]);
    g.production(nonbrace_macro_group, [lp, macro_tokens, rp]);
    g.production(nonbrace_macro_group, [ls, macro_tokens, rs]);
    g.production(brace_macro_group, [lb, macro_tokens, rb]);
    g.production(macro_tokens, []);
    g.production(macro_tokens, [macro_tokens, macro_token]);
    g.production(macro_token, [macro_group]);
    for token in tokens.iter().chain(&kw).copied() {
        if ![lb, rb, lp, rp, ls, rs].contains(&token) {
            g.production(macro_token, [token]);
        }
    }
    for (open, close) in [(lp, rp), (lb, rb), (ls, rs)] {
        g.production(macro_matcher, [open, macro_matcher_tokens, close]);
        g.production(macro_transcriber, [open, macro_transcriber_tokens, close]);
    }
    g.production(macro_matcher_tokens, []);
    g.production(macro_matcher_tokens, [macro_matcher_nonempty]);
    g.production(macro_matcher_nonempty, [macro_matcher_token]);
    g.production(
        macro_matcher_nonempty,
        [macro_matcher_nonempty, macro_matcher_token],
    );
    g.production(macro_matcher_token, [macro_matcher]);
    g.production(macro_matcher_token, [macro_metavariable]);
    g.production(macro_matcher_token, [macro_matcher_repetition]);
    g.production(macro_metavariable, [dollar, identifier, colon, identifier]);
    g.production(macro_transcriber_tokens, []);
    g.production(
        macro_transcriber_tokens,
        [macro_transcriber_tokens, macro_transcriber_token],
    );
    g.production(macro_transcriber_token, [macro_transcriber]);
    g.production(macro_transcriber_token, [macro_substitution]);
    g.production(macro_transcriber_token, [macro_transcriber_repetition]);
    g.production(macro_substitution, [dollar, identifier]);
    g.production(macro_substitution, [dollar, crate_identifier]);
    for repeat in [star, plus, question] {
        g.production(
            macro_matcher_repetition,
            [dollar, lp, macro_matcher_nonempty, rp, repeat],
        );
        g.production(
            macro_transcriber_repetition,
            [dollar, lp, macro_transcriber_tokens, rp, repeat],
        );
    }
    for repeat in [star, plus] {
        for separator in [comma, semi] {
            g.production(
                macro_matcher_repetition,
                [dollar, lp, macro_matcher_nonempty, rp, separator, repeat],
            );
            g.production(
                macro_transcriber_repetition,
                [dollar, lp, macro_transcriber_tokens, rp, separator, repeat],
            );
        }
    }
    for token in tokens.iter().chain(&kw).copied() {
        if ![lb, rb, lp, rp, ls, rs, dollar].contains(&token) {
            g.production(macro_matcher_token, [token]);
            g.production(macro_transcriber_token, [token]);
        }
    }
    g.production(args, [lp, rp]);
    g.production(args, [lp, arg_list, rp]);
    g.production(block_argument, [block]);
    g.production(arg_list, [expr]);
    g.production(arg_list, [block_argument]);
    g.production(arg_list, [arg_list, comma, expr]);
    g.production(arg_list, [arg_list, comma, block_argument]);
    g.production(arg_list, [arg_list, comma]);
    g.production(if_statement, [if_kw, condition_expr, block]);
    let elseif_statement = g.nonterminal("else_if_statement", true);
    g.production(
        if_statement,
        [if_kw, condition_expr, block, else_kw, elseif_statement],
    );
    g.production(
        if_statement,
        [if_kw, let_kw, pattern, eq, condition_expr, block],
    );
    g.production(
        if_statement,
        [
            if_kw,
            let_kw,
            pattern,
            eq,
            condition_expr,
            block,
            else_kw,
            elseif_statement,
        ],
    );
    g.production(elseif_statement, [if_kw, condition_expr, block]);
    g.production(
        elseif_statement,
        [if_kw, condition_expr, block, else_kw, elseif_statement],
    );
    g.production(
        elseif_statement,
        [if_kw, let_kw, pattern, eq, condition_expr, block],
    );
    g.production(
        elseif_statement,
        [
            if_kw,
            let_kw,
            pattern,
            eq,
            condition_expr,
            block,
            else_kw,
            elseif_statement,
        ],
    );
    g.production(
        if_expr,
        [
            if_kw,
            let_kw,
            pattern,
            eq,
            condition_expr,
            block,
            else_kw,
            block,
        ],
    );
    g.production(
        if_expr,
        [
            if_kw,
            let_kw,
            pattern,
            eq,
            condition_expr,
            block,
            else_kw,
            if_expr,
        ],
    );
    g.production(if_expr, [if_kw, condition_expr, block, else_kw, block]);
    g.production(if_expr, [if_kw, condition_expr, block, else_kw, if_expr]);
    g.production(loop_expr, [loop_kw, block]);
    g.production(while_expr, [while_kw, condition_expr, block]);
    g.production(
        while_expr,
        [while_kw, let_kw, pattern, eq, condition_expr, block],
    );
    g.production(for_expr, [for_kw, pattern, in_kw, condition_expr, block]);
    g.production(match_expr, [match_kw, condition_expr, lb, match_arms, rb]);
    g.production(match_arms, []);
    g.production(match_arms, [match_arm_list]);
    let block_match_arm = g.nonterminal("block_match_arm", true);
    let match_arm_value = g.nonterminal("match_arm_value", true);
    let match_arm_return = g.nonterminal("match_arm_return_expression", true);
    let match_pattern_alternatives = g.nonterminal("match_pattern_alternatives", true);
    let match_arm_head = g.nonterminal("match_arm_head", true);
    g.production(match_arm_list, [match_arm]);
    g.production(match_arm_list, [match_arm, comma]);
    g.production(match_arm_list, [match_arm, comma, match_arm_list]);
    g.production(match_arm_list, [block_match_arm]);
    g.production(match_arm_list, [block_match_arm, comma]);
    g.production(match_arm_list, [block_match_arm, match_arm_list]);
    g.production(match_arm_list, [block_match_arm, comma, match_arm_list]);
    g.production(match_arm_head, [match_pattern_alternatives]);
    g.production(
        match_arm_head,
        [match_pattern_alternatives, if_kw, condition_expr],
    );
    g.production(match_arm, [match_arm_head, fat_arrow, match_arm_value]);
    g.production(block_match_arm, [match_arm_head, fat_arrow, block]);
    g.production(match_arm_value, [expr]);
    g.production(match_arm_value, [match_arm_return]);
    g.production(match_arm_return, [return_kw]);
    g.production(match_arm_return, [return_kw, expr]);
    g.production(match_pattern_alternatives, [match_pattern]);
    g.production(
        match_pattern_alternatives,
        [match_pattern_alternatives, pipe, match_pattern],
    );
    g.production(
        struct_item,
        [visibility, struct_kw, identifier, lb, fields, rb],
    );
    g.production(
        struct_item,
        [
            visibility,
            struct_kw,
            identifier,
            where_clause,
            lb,
            fields,
            rb,
        ],
    );
    g.production(
        struct_item,
        [
            visibility,
            struct_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lb,
            fields,
            rb,
        ],
    );
    g.production(
        struct_item,
        [
            visibility,
            struct_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            tuple_fields,
            semi,
        ],
    );
    g.production(struct_item, [visibility, struct_kw, identifier, semi]);
    g.production(
        struct_item,
        [visibility, struct_kw, identifier, tuple_fields, semi],
    );
    g.production(
        struct_item,
        [
            visibility,
            struct_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            semi,
        ],
    );
    g.production(
        struct_item,
        [
            visibility,
            struct_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            where_clause,
            lb,
            fields,
            rb,
        ],
    );
    g.production(tuple_field, [ty]);
    g.production(tuple_field, [pub_kw, ty]);
    g.production(tuple_field, [pub_kw, lp, identifier, rp, ty]);
    g.production(tuple_field, [pub_kw, lp, crate_identifier, rp, ty]);
    g.production(tuple_field, [statement_attributes, ty]);
    g.production(tuple_field, [statement_attributes, pub_kw, ty]);
    g.production(
        tuple_field,
        [statement_attributes, pub_kw, lp, identifier, rp, ty],
    );
    g.production(
        tuple_field,
        [statement_attributes, pub_kw, lp, crate_identifier, rp, ty],
    );
    g.production(tuple_fields, [lp, tuple_field, rp]);
    g.production(tuple_fields, [lp, tuple_field_list, rp]);
    g.production(tuple_fields, [lp, rp]);
    g.production(tuple_fields, [lp, tuple_field, comma, rp]);
    g.production(tuple_fields, [lp, tuple_field_list, comma, rp]);
    g.production(tuple_field_list, [tuple_field, comma, tuple_field]);
    g.production(tuple_field_list, [tuple_field_list, comma, tuple_field]);
    g.production(fields, []);
    g.production(fields, [field]);
    g.production(fields, [fields, comma, field]);
    g.production(fields, [fields, comma]);
    g.production(field, [visibility, identifier, colon, ty]);
    g.production(
        field,
        [statement_attributes, visibility, identifier, colon, ty],
    );
    g.production(
        enum_item,
        [visibility, enum_kw, identifier, lb, variants, rb],
    );
    g.production(
        enum_item,
        [
            visibility,
            enum_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lb,
            variants,
            rb,
        ],
    );
    g.production(variants, []);
    g.production(variants, [variant]);
    g.production(variants, [variants, comma, variant]);
    g.production(variants, [variant_attributes, variant]);
    g.production(variants, [variants, comma, variant_attributes, variant]);
    g.production(variant_attributes, [outer_attribute]);
    g.production(variant_attributes, [variant_attributes, outer_attribute]);
    g.production(variants, [variants, comma]);
    g.production(variant, [identifier]);
    g.production(variant, [identifier, tuple_fields]);
    g.production(variant, [identifier, lb, fields, rb]);
    g.production(impl_item, [impl_kw, type_path, lb, items, rb]);
    g.production(impl_item, [impl_kw, type_path, where_clause, lb, items, rb]);
    g.production(impl_item, [impl_kw, type_path, for_kw, ty, lb, items, rb]);
    g.production(
        impl_item,
        [impl_kw, type_path, for_kw, ty, where_clause, lb, items, rb],
    );
    g.production(
        trait_item,
        [visibility, trait_kw, identifier, lb, trait_members, rb],
    );
    g.production(
        trait_item,
        [
            visibility,
            trait_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lb,
            trait_members,
            rb,
        ],
    );
    g.production(
        trait_item,
        [
            visibility,
            trait_kw,
            identifier,
            colon,
            bounds,
            lb,
            trait_members,
            rb,
        ],
    );
    g.production(
        trait_item,
        [
            visibility,
            trait_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            colon,
            bounds,
            lb,
            trait_members,
            rb,
        ],
    );
    g.production(trait_members, []);
    g.production(trait_members, [trait_members, trait_member]);
    g.production(trait_member, [trait_method]);
    g.production(trait_member, [statement_attributes, trait_method]);
    g.production(trait_member, [function]);
    g.production(trait_member, [statement_attributes, function]);
    g.production(trait_member, [associated_type]);
    g.production(trait_member, [associated_constant]);
    g.production(trait_member, [statement_attributes, associated_constant]);
    g.production(associated_constant, [const_kw, identifier, colon, ty, semi]);
    g.production(
        associated_constant,
        [const_kw, identifier, colon, ty, eq, expr, semi],
    );
    g.production(associated_type, [type_kw, identifier, semi]);
    g.production(associated_type, [type_kw, identifier, colon, bounds, semi]);
    g.production(associated_type, [type_kw, identifier, eq, ty, semi]);
    g.production(
        associated_type,
        [type_kw, identifier, colon, bounds, eq, ty, semi],
    );
    g.production(
        trait_method,
        [visibility, fn_kw, identifier, lp, params, rp, semi],
    );
    g.production(
        trait_method,
        [
            visibility,
            fn_kw,
            identifier,
            lp,
            params,
            rp,
            where_clause,
            semi,
        ],
    );
    g.production(
        trait_method,
        [
            visibility, fn_kw, identifier, lp, params, rp, arrow, ty, semi,
        ],
    );
    g.production(
        trait_method,
        [
            visibility,
            fn_kw,
            identifier,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            semi,
        ],
    );
    g.production(
        trait_method,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            where_clause,
            semi,
        ],
    );
    g.production(
        trait_method,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            where_clause,
            semi,
        ],
    );
    g.production(
        trait_method,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            semi,
        ],
    );
    g.production(
        trait_method,
        [
            visibility,
            fn_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            lp,
            params,
            rp,
            arrow,
            ty,
            semi,
        ],
    );
    g.production(
        impl_item,
        [
            impl_kw,
            lt,
            generic_param_list,
            gt,
            type_path,
            lb,
            items,
            rb,
        ],
    );
    g.production(
        impl_item,
        [
            impl_kw,
            lt,
            generic_param_list,
            gt,
            type_path,
            for_kw,
            ty,
            lb,
            items,
            rb,
        ],
    );
    g.production(
        impl_item,
        [
            impl_kw,
            lt,
            generic_param_list,
            gt,
            type_path,
            where_clause,
            lb,
            items,
            rb,
        ],
    );
    g.production(
        impl_item,
        [
            impl_kw,
            lt,
            generic_param_list,
            gt,
            type_path,
            for_kw,
            ty,
            where_clause,
            lb,
            items,
            rb,
        ],
    );
    g.production(where_clause, [where_kw, where_predicates]);
    g.production(where_predicates, [where_predicate]);
    g.production(where_predicates, [where_predicates, comma, where_predicate]);
    g.production(where_predicates, [where_predicates, comma]);
    g.production(where_predicate, [type_path, colon, bounds]);
    g.production(where_predicate, [qualified_type, colon, bounds]);
    g.production(
        where_predicate,
        [for_kw, lt, lifetime, gt, type_path, colon, bounds],
    );
    g.production(
        where_predicate,
        [for_kw, lt, lifetime, gt, qualified_type, colon, bounds],
    );
    g.production(
        where_predicate,
        [
            for_kw,
            lt,
            lifetime,
            gt,
            higher_ranked_reference_type,
            colon,
            bounds,
        ],
    );
    g.production(higher_ranked_reference_type, [amp, lifetime, ty]);
    g.production(
        qualified_type,
        [lt, ty, as_kw, type_path, gt, path_sep, type_path],
    );
    g.production(
        qualified_expression,
        [lt, ty, as_kw, type_path, gt, path_sep, path],
    );
    g.production(qualified_expression, [lt, ty, gt, path_sep, path]);
    g.production(use_item, [visibility, use_kw, use_tree, semi]);
    g.production(use_tree, [path]);
    g.production(use_tree, [path, as_kw, identifier]);
    g.production(use_tree, [path, path_sep, star]);
    g.production(use_tree, [star]);
    g.production(use_tree, [path, path_sep, lb, use_tree_list, rb]);
    g.production(use_tree, [path, path_sep, lb, use_tree_list, comma, rb]);
    g.production(use_tree_list, [use_tree]);
    g.production(use_tree_list, [use_tree_list, comma, use_tree]);
    g.production(alias_item, [visibility, type_kw, identifier, eq, ty, semi]);
    g.production(
        alias_item,
        [
            visibility,
            type_kw,
            identifier,
            lt,
            generic_param_list,
            gt,
            eq,
            ty,
            semi,
        ],
    );
    // The lexer keeps adjacent `>=` as one token.
    g.production(
        alias_item,
        [
            visibility,
            type_kw,
            identifier,
            lt,
            generic_param_list,
            ge,
            ty,
            semi,
        ],
    );
    g.production(
        const_item,
        [visibility, const_kw, identifier, colon, ty, eq, expr, semi],
    );
    g.production(
        const_item,
        [visibility, const_kw, identifier, colon, ty, eq, block, semi],
    );
    g.production(
        static_item,
        [visibility, static_kw, identifier, colon, ty, eq, expr, semi],
    );
    g.production(const_item, [visibility, const_kw, const_function]);
    g.production(
        const_function,
        [fn_kw, identifier, lp, params, rp, arrow, ty, block],
    );
    g.production(const_function, [fn_kw, identifier, lp, params, rp, block]);

    let function_inner_block = g.nonterminal("function_inner_block", true);
    let function_inner_attributes = g.nonterminal("function_inner_attributes", true);
    let function_inner_attribute = g.nonterminal("function_inner_attribute", true);
    g.production(inner_attribute, [inner_attribute_start, ls, meta_item, rs]);
    g.production(
        function_inner_attribute,
        [inner_attribute_start, ls, meta_item, rs],
    );
    g.production(
        function_inner_block,
        [lb, function_inner_attributes, stmts, tail, rb],
    );
    g.production(function_inner_attributes, [function_inner_attribute]);
    g.production(
        function_inner_attributes,
        [function_inner_attributes, function_inner_attribute],
    );
    // Keep all original body routes and append their inner-attribute counterparts.
    for (context, signatures) in [
        (
            function,
            vec![
                vec![visibility, fn_kw, identifier, lp, params, rp, arrow, ty],
                vec![
                    visibility, async_kw, fn_kw, identifier, lp, params, rp, arrow, ty,
                ],
                vec![visibility, fn_kw, identifier, lp, params, rp],
                vec![
                    visibility,
                    fn_kw,
                    identifier,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                    where_clause,
                ],
                vec![
                    visibility,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    where_clause,
                ],
                vec![
                    visibility,
                    async_kw,
                    fn_kw,
                    identifier,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                    where_clause,
                ],
                vec![
                    visibility,
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                    where_clause,
                ],
                vec![
                    visibility,
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    where_clause,
                ],
                vec![visibility, async_kw, fn_kw, identifier, lp, params, rp],
                vec![visibility, fn_kw, identifier, lp, params, rp, where_clause],
                vec![
                    visibility,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                ],
                vec![
                    visibility,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                ],
                vec![
                    visibility,
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                ],
                vec![
                    visibility,
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                ],
                vec![
                    visibility,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                    where_clause,
                ],
            ],
        ),
        (
            block_function,
            vec![
                vec![fn_kw, identifier, lp, params, rp],
                vec![fn_kw, identifier, lp, params, rp, where_clause],
                vec![async_kw, fn_kw, identifier, lp, params, rp],
                vec![async_kw, fn_kw, identifier, lp, params, rp, arrow, ty],
                vec![async_kw, fn_kw, identifier, lp, params, rp, where_clause],
                vec![fn_kw, identifier, lp, params, rp, arrow, ty],
                vec![
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                ],
                vec![
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                ],
                vec![
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    where_clause,
                ],
                vec![
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                    where_clause,
                ],
                vec![
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                ],
                vec![
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                ],
                vec![
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    where_clause,
                ],
                vec![
                    async_kw,
                    fn_kw,
                    identifier,
                    lt,
                    generic_param_list,
                    gt,
                    lp,
                    params,
                    rp,
                    arrow,
                    ty,
                    where_clause,
                ],
            ],
        ),
        (
            const_function,
            vec![
                vec![fn_kw, identifier, lp, params, rp, arrow, ty],
                vec![fn_kw, identifier, lp, params, rp],
            ],
        ),
    ] {
        for mut signature in signatures {
            signature.push(function_inner_block);
            g.production(context, signature);
        }
    }
    g.production(stmt, [block]);
    g.production(attributed_stmt, [statement_attributes, block]);
    // The existing match statement owns its first semicolon.
    // Keep the statement level without allowing an immediate empty statement.
    for rhs in [
        vec![local, semi],
        vec![attributed_stmt],
        vec![struct_item],
        vec![impl_item],
        vec![use_item],
        vec![const_item],
        vec![statement_attributes, const_item],
        vec![static_item],
        vec![statement_attributes, static_item],
        vec![macro_rules_definition],
        vec![block_function],
        vec![statement_expr, semi],
        vec![bare_match_expr, semi],
        vec![return_kw, semi],
        vec![return_kw, expr, semi],
        vec![break_kw, semi],
        vec![break_kw, expr, semi],
        vec![continue_kw, semi],
        vec![block],
    ] {
        g.production(nonempty_statement, rhs);
    }
    g.start(document);
    let _ = (
        tokens,
        loop_expr,
        star,
        range,
        pipe,
        caret,
        as_kw,
        const_kw,
        static_kw,
        mod_kw,
        break_kw,
        continue_kw,
        return_kw,
        self_type_kw,
        mut_kw,
        mul_eq,
        div_eq,
        rem_eq,
    );
    g.compile()
}

fn identifier() -> Regex {
    let first = Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::byte(b'_'),
    ]);
    Regex::sequence([
        first.clone(),
        Regex::choice([first, Regex::range(b'0', b'9')]).zero_or_more(),
    ])
}
fn integer_pattern() -> Regex {
    let d = Regex::range(b'0', b'9');
    let binary = Regex::range(b'0', b'1');
    Regex::choice([
        Regex::sequence([
            d.clone(),
            Regex::choice([d, Regex::byte(b'_')]).zero_or_more(),
        ]),
        Regex::sequence([
            Regex::literal("0b"),
            Regex::byte(b'_').zero_or_more(),
            binary.clone(),
            Regex::choice([binary, Regex::byte(b'_')]).zero_or_more(),
        ]),
    ])
}
fn float_pattern() -> Regex {
    let d = Regex::range(b'0', b'9');
    Regex::sequence([d.clone().one_or_more(), Regex::byte(b'.'), d.one_or_more()])
}
fn quoted(quote: u8, repeat: bool, limit: u16, multiline: bool) -> Regex {
    let simple_escape = Regex::sequence([Regex::byte(b'\\'), Regex::bytes(b"\\\"'nrt0")]);
    let hex_digit = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let first_hex_digit = if limit == 128 {
        hex_digit.clone()
    } else {
        Regex::range(b'0', b'7')
    };
    let hex_escape = Regex::sequence([Regex::literal("\\x"), first_hex_digit, hex_digit]);
    let escaped = Regex::choice([simple_escape, hex_escape]);
    let continuation = Regex::choice([
        Regex::sequence([Regex::byte(b'\\'), Regex::byte(b'\n')]),
        Regex::sequence([Regex::byte(b'\\'), Regex::byte(b'\r'), Regex::byte(b'\n')]),
    ]);
    let escape = if multiline {
        Regex::choice([escaped, continuation])
    } else {
        escaped
    };
    let mut ranges = Vec::new();
    let excluded = if multiline {
        vec![quote, b'\\', b'\r']
    } else {
        vec![quote, b'\\', b'\n', b'\r']
    };
    let mut start = 1u16;
    for byte in 1..=limit {
        if byte == limit || excluded.contains(&(byte as u8)) {
            if start < byte {
                ranges.push((start as u8, (byte - 1) as u8));
            }
            start = byte + 1;
        }
    }
    let raw = Regex::Bytes(ranges);
    let raw_crlf = Regex::sequence([Regex::byte(b'\r'), Regex::byte(b'\n')]);
    let unit = if multiline {
        Regex::choice([escape, raw_crlf, raw])
    } else {
        Regex::choice([escape, raw])
    };
    Regex::sequence([
        Regex::byte(quote),
        if repeat { unit.zero_or_more() } else { unit },
        Regex::byte(quote),
    ])
}

fn raw_quoted(prefix: &str, limit: u8) -> Regex {
    let unit = |last_excluded| {
        Regex::choice([
            Regex::Bytes(vec![
                (0, b'\r' - 1),
                (b'\r' + 1, b'"' - 1),
                (last_excluded + 1, limit),
            ]),
            Regex::literal("\r\n"),
        ])
    };
    let n = unit(b'"');
    let c = unit(b'#');
    Regex::choice((0..=3).map(|hash_count| {
        let hashes = Regex::byte(b'#').repeat(hash_count, Some(hash_count));
        let body = if hash_count == 0 {
            n.clone().zero_or_more()
        } else {
            let partial = Regex::sequence([
                Regex::byte(b'"'),
                Regex::byte(b'#').repeat(0, Some(hash_count - 1)),
            ]);
            // A partial closer must end before a non-hash unit or another quote.
            // The body cannot consume the first complete closer.
            Regex::sequence([
                n.clone().zero_or_more(),
                Regex::sequence([
                    partial.clone().one_or_more(),
                    c.clone(),
                    n.clone().zero_or_more(),
                ])
                .zero_or_more(),
                partial.zero_or_more(),
            ])
        };
        Regex::sequence([
            Regex::literal(prefix),
            hashes.clone(),
            Regex::byte(b'"'),
            body,
            Regex::byte(b'"'),
            hashes,
        ])
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn try_lex_first(source: &[u8]) -> Option<(&'static [u8], usize)> {
        let tables = grammar();
        let transitions = unsafe {
            std::slice::from_raw_parts(
                tables.lex_transitions,
                tables.lexer_state_count as usize * 256,
            )
        };
        let accepts = unsafe {
            std::slice::from_raw_parts(tables.lex_accepts, tables.lexer_state_count as usize)
        };
        let names = unsafe {
            std::slice::from_raw_parts(tables.symbol_names, tables.symbol_count as usize)
        };
        let mut state = 0usize;
        let mut accepted = None;
        for (index, &byte) in source.iter().enumerate() {
            let next = transitions[state * 256 + usize::from(byte)];
            if next == asast_abi::NONE {
                break;
            }
            state = next as usize;
            if accepts[state] != asast_abi::NONE {
                accepted = Some((accepts[state] as usize, index + 1));
            }
        }
        let (symbol, end) = accepted?;
        let name = names[symbol];
        let bytes = unsafe { std::slice::from_raw_parts(name.data.cast::<u8>(), name.len) };
        Some((bytes, end))
    }

    fn lex_first(source: &[u8]) -> (&'static [u8], usize) {
        try_lex_first(source).expect("nonempty token")
    }

    #[test]
    fn build_compiles_tables() {
        let tables = build().expect("Rust subset grammar compiles");
        eprintln!("Rust LR states: {}", tables.as_abi().state_count);
        assert!(tables.as_abi().state_count > 0);
    }

    #[test]
    fn grammar_is_static() {
        let tables = grammar();
        assert!(std::ptr::eq(tables, grammar()));
        assert_eq!(tables.abi_version, asast_abi::ABI_VERSION);
        assert!(tables.state_count > 0);
    }

    #[test]
    fn decimal_and_binary_integer_lexing_preserves_separators_and_boundaries() {
        for (source, expected, end) in [
            ("0", "integer", 1),
            ("42", "integer", 2),
            ("3_000_000", "integer", 9),
            ("12_345_678", "integer", 10),
            ("1__2_", "integer", 5),
            ("9_", "integer", 2),
            ("0_0", "integer", 3),
            ("0b0001", "integer", 6),
            ("0b1010_0101", "integer", 11),
            ("0b_101_", "integer", 7),
            ("0b1__0_", "integer", 7),
            ("0b1..=4", "integer", 3),
            ("0b1x", "integer", 3),
            ("0b", "integer", 1),
            ("0b_", "integer", 1),
            ("0b2", "integer", 1),
            ("0b102", "integer", 4),
            ("0B1", "integer", 1),
            ("0xff", "integer", 1),
            ("_3", "identifier", 2),
            ("_", "identifier", 1),
            ("as", "keyword_as", 2),
            ("aspect", "identifier", 6),
            ("3_000_000x", "integer", 9),
            ("3_000_000..=4", "integer", 9),
            ("123.5", "float", 5),
            ("1.80)", "float", 4),
            ("1.80,", "float", 4),
            ("1..80", "integer", 1),
            ("1.80.0", "float", 4),
            ("1_80.0", "integer", 4),
            ("ref", "keyword_ref", 3),
            ("refmut", "identifier", 6),
            ("reference", "identifier", 9),
            ("&", "&", 1),
            ("&&", "&&", 2),
            ("&=", "&=", 2),
            ("&=!mask", "&=", 2),
            ("^", "^", 1),
            ("^=", "^=", 2),
            ("|", "|", 1),
            ("||", "||", 2),
            ("|=", "|=", 2),
            ("==", "==", 2),
            ("..=", "punct_..=", 3),
        ] {
            assert_eq!(
                lex_first(source.as_bytes()),
                (expected.as_bytes(), end),
                "{source}"
            );
        }
    }

    #[test]
    fn raw_string_lexing_preserves_delimiters_suffixes_and_boundaries() {
        for (prefix, expected) in [("r", "string"), ("br", "byte_string")] {
            for hash_count in 0..=3 {
                let hashes = "#".repeat(hash_count);
                let mut bodies = vec![
                    String::new(),
                    "raw \\n // /* \0".to_owned(),
                    "line\nnext\r\nlast".to_owned(),
                ];
                for partial_count in 0..hash_count {
                    let partial = format!("\"{}", "#".repeat(partial_count));
                    bodies.push(format!("a{partial}b"));
                    bodies.push(partial.clone());
                    bodies.push(format!("{partial}{partial}b{partial}"));
                }
                for body in bodies {
                    for suffix in ["", "suffix_0123456789", "_name", "_1", "__", "if", "as"] {
                        let source = format!("{prefix}{hashes}\"{body}\"{hashes}{suffix}");
                        assert_eq!(
                            lex_first(source.as_bytes()),
                            (expected.as_bytes(), source.len()),
                            "{source:?}"
                        );
                    }
                }
                for suffix in ["", "suffix_0123456789"] {
                    let first = format!("{prefix}{hashes}\"first\"{hashes}{suffix}");
                    for rest in [format!(" later\"{hashes}"), format!(";{first}")] {
                        let source = format!("{first}{rest}");
                        assert_eq!(
                            lex_first(source.as_bytes()),
                            (expected.as_bytes(), first.len()),
                            "{source:?}"
                        );
                    }
                }
                let unsuffixed = format!("{prefix}{hashes}\"body\"{hashes}");
                let invalid_suffix = format!("{unsuffixed}_");
                assert_eq!(
                    lex_first(invalid_suffix.as_bytes()),
                    (&b"invalid_raw_string_suffix"[..], invalid_suffix.len()),
                    "{invalid_suffix:?}"
                );
                for rest in ["1", "#"] {
                    let source = format!("{unsuffixed}{rest}");
                    assert_eq!(
                        lex_first(source.as_bytes()),
                        (expected.as_bytes(), unsuffixed.len()),
                        "{source:?}"
                    );
                }
                for body in ["a\rb", "a\r\r\nb"] {
                    let source = format!("{prefix}{hashes}\"{body}\"{hashes}");
                    assert_eq!(
                        lex_first(source.as_bytes()),
                        (&b"identifier"[..], prefix.len()),
                        "{source:?}"
                    );
                }
                let unfinished = format!("{prefix}{hashes}\"unterminated");
                assert_eq!(
                    lex_first(unfinished.as_bytes()),
                    (&b"identifier"[..], prefix.len()),
                    "{unfinished:?}"
                );
                if hash_count > 0 {
                    let mismatched =
                        format!("{prefix}{hashes}\"body\"{}", "#".repeat(hash_count - 1));
                    assert_eq!(
                        lex_first(mismatched.as_bytes()),
                        (&b"identifier"[..], prefix.len()),
                        "{mismatched:?}"
                    );
                }
                for body in ["café", "🦀"] {
                    let source = format!("{prefix}{hashes}\"{body}\"{hashes}");
                    let wanted = if prefix == "r" {
                        (expected.as_bytes(), source.len())
                    } else {
                        (&b"identifier"[..], prefix.len())
                    };
                    assert_eq!(lex_first(source.as_bytes()), wanted, "{source:?}");
                }
            }
            let unsupported = format!("{prefix}####\"body\"####");
            assert_eq!(
                lex_first(unsupported.as_bytes()),
                (&b"identifier"[..], prefix.len()),
                "{unsupported:?}"
            );
        }
        for (source, expected) in [
            ("\"old\\ntext\"", "string"),
            ("b\"old\\ntext\"", "byte_string"),
            ("\"line\nnext\r\nlast\"", "string"),
            ("b\"line\nnext\r\nlast\"", "byte_string"),
            ("r", "identifier"),
            ("br", "identifier"),
            ("rust", "identifier"),
            ("brown", "identifier"),
        ] {
            assert_eq!(
                lex_first(source.as_bytes()),
                (expected.as_bytes(), source.len()),
                "{source:?}"
            );
        }
    }

    #[test]
    fn hex_escapes_preserve_literal_ranges_and_two_digit_boundaries() {
        for (prefix, quote, expected, byte_literal) in [
            ("\"", '"', "string", false),
            ("'", '\'', "character", false),
            ("b\"", '"', "byte_string", true),
            ("b'", '\'', "byte_character", true),
        ] {
            for value in 0..=255 {
                for digits in [format!("{value:02x}"), format!("{value:02X}")] {
                    let source = format!("{prefix}\\x{digits}{quote}");
                    let wanted = if byte_literal || value < 128 {
                        Some((expected.as_bytes(), source.len()))
                    } else {
                        None
                    };
                    assert_eq!(try_lex_first(source.as_bytes()), wanted, "{source:?}");
                }
            }
            for escape in ["x", "x0", "xG0", "x0g", "xFG", "X00"] {
                let source = format!("{prefix}\\{escape}{quote}");
                let wanted = if byte_literal {
                    Some((&b"identifier"[..], 1))
                } else {
                    None
                };
                assert_eq!(try_lex_first(source.as_bytes()), wanted, "{source:?}");
            }
            let source = format!("{prefix}\\x000{quote}");
            let wanted = if quote == '"' {
                Some((expected.as_bytes(), source.len()))
            } else if byte_literal {
                Some((&b"identifier"[..], 1))
            } else {
                None
            };
            assert_eq!(try_lex_first(source.as_bytes()), wanted, "{source:?}");
        }
    }

    #[test]
    fn nested_generic_where_functions_compile_into_grammar() {
        let tables = grammar();
        let names = unsafe {
            std::slice::from_raw_parts(tables.symbol_names, tables.symbol_count as usize)
        };
        assert!(names.iter().any(|name| {
            let bytes = unsafe { std::slice::from_raw_parts(name.data.cast::<u8>(), name.len) };
            bytes == b"block_function_item"
        }));
    }

    #[test]
    fn extended_types_have_named_nodes() {
        let tables = build().expect("extended Rust grammar compiles");
        let names = unsafe {
            std::slice::from_raw_parts(
                tables.as_abi().symbol_names,
                tables.as_abi().symbol_count as usize,
            )
        };
        let flags = unsafe {
            std::slice::from_raw_parts(
                tables.as_abi().symbol_flags,
                tables.as_abi().symbol_count as usize,
            )
        };
        for expected in [
            "trait_method",
            "block_function_item",
            "type_argument",
            "generic_parameter",
            "const_generic_parameter",
            "type_alias",
            "meta_item",
            "tuple_fields",
            "tuple_field",
            "type_bounds",
            "associated_type",
            "associated_constant",
            "type",
            "type_no_bounds",
            "grouped_type",
            "grouped_dynamic_type",
            "long_tuple_type",
            "long_tuple_type_elements",
            "crate_identifier",
            "extern_crate_item",
            "extern_crate_name",
            "nonbrace_macro_token_group",
            "brace_macro_token_group",
            "parameter_attributes",
            "block_argument",
            "block_initializer",
            "function_inner_block",
            "function_inner_attributes",
            "function_inner_attribute",
            "empty_statement",
            "array_length",
            "macro_type",
            "qualified_type",
            "qualified_expression",
            "full_range_expression",
            "prefix_range_expression",
            "condition_prefix_range_expression",
            "statement_prefix_range_expression",
            "where_predicate",
            "async_block_expression",
            "pattern",
            "tuple_pattern",
            "slice_pattern",
            "tuple_struct_pattern",
            "tuple_struct_rest",
            "ref_binding_pattern",
            "match_expression",
            "match_arms",
            "match_arm_list",
            "match_arm",
            "block_match_arm",
            "match_arm_head",
            "match_arm_value",
            "match_arm_return_expression",
            "block_tail_return_expression",
            "block_tail_break_expression",
            "match_pattern",
            "match_pattern_alternatives",
            "nested_pattern_alternatives",
            "struct_pattern",
            "struct_pattern_fields",
            "struct_pattern_field_list",
            "struct_pattern_field",
            "struct_pattern_rest",
            "closure_parameters",
            "closure_expression",
            "condition_closure_expression",
            "statement_expression",
            "statement_assignment_expression",
            "statement_logical_or_expression",
            "statement_logical_and_expression",
            "statement_comparison_expression",
            "bitwise_or_expression",
            "bitwise_xor_expression",
            "bitwise_and_expression",
            "condition_bitwise_or_expression",
            "condition_bitwise_xor_expression",
            "condition_bitwise_and_expression",
            "statement_bitwise_or_expression",
            "statement_bitwise_xor_expression",
            "statement_bitwise_and_expression",
            "statement_additive_expression",
            "cast_expression",
            "cast_type",
            "condition_cast_expression",
            "statement_cast_expression",
            "cast_expression_trailing_cast",
            "multiplicative_expression_trailing_cast",
            "additive_expression_trailing_cast",
            "bitwise_and_expression_trailing_cast",
            "bitwise_xor_expression_trailing_cast",
            "bitwise_or_expression_trailing_cast",
            "nonrange_comparison_expression_trailing_cast",
            "condition_cast_expression_trailing_cast",
            "condition_multiplicative_expression_trailing_cast",
            "condition_additive_expression_trailing_cast",
            "condition_bitwise_and_expression_trailing_cast",
            "condition_bitwise_xor_expression_trailing_cast",
            "condition_bitwise_or_expression_trailing_cast",
            "condition_nonrange_comparison_expression_trailing_cast",
            "statement_cast_expression_trailing_cast",
            "statement_multiplicative_expression_trailing_cast",
            "statement_additive_expression_trailing_cast",
            "statement_bitwise_and_expression_trailing_cast",
            "statement_bitwise_xor_expression_trailing_cast",
            "statement_bitwise_or_expression_trailing_cast",
            "statement_nonrange_comparison_expression_trailing_cast",
            "statement_unary_expression",
            "statement_postfix_expression",
            "statement_primary_expression",
            "bare_match_expression",
            "bare_match_assignment_expression",
            "bare_match_logical_or_expression",
            "bare_match_logical_and_expression",
            "bare_match_comparison_expression",
            "bare_match_bitwise_or_expression",
            "bare_match_bitwise_xor_expression",
            "bare_match_bitwise_and_expression",
            "bare_match_additive_expression",
            "bare_match_multiplicative_expression",
            "bare_match_cast_expression",
            "bare_match_unary_expression",
            "bare_match_postfix_expression",
            "bare_match_primary_expression",
            "struct_expression",
            "struct_expression_field",
            "struct_update",
            "condition_expression",
            "tuple_expression",
            "function_pointer_type",
            "callable_trait_bound",
            "higher_ranked_trait_bound",
            "higher_ranked_reference_type",
            "dynamic_trait_object_type",
            "macro_invocation_item",
            "macro_rules_definition",
            "macro_rule",
            "macro_matcher",
            "macro_metavariable",
            "macro_matcher_repetition",
            "macro_transcriber",
            "macro_substitution",
            "macro_transcriber_repetition",
            "const_function",
            "statement",
            "nonempty_statement",
            "bare_match_continuation",
            "trait_method",
            "parameter",
        ] {
            let symbol = names
                .iter()
                .position(|name| {
                    let bytes =
                        unsafe { std::slice::from_raw_parts(name.data.cast::<u8>(), name.len) };
                    bytes == expected.as_bytes()
                })
                .unwrap_or_else(|| panic!("missing named node {expected}"));
            if matches!(
                expected,
                "type"
                    | "type_no_bounds"
                    | "type_alias"
                    | "meta_item"
                    | "tuple_fields"
                    | "tuple_field"
                    | "generic_parameter"
                    | "grouped_type"
                    | "grouped_dynamic_type"
                    | "long_tuple_type"
                    | "crate_identifier"
                    | "extern_crate_item"
                    | "extern_crate_name"
                    | "nonbrace_macro_token_group"
                    | "brace_macro_token_group"
                    | "parameter_attributes"
                    | "block_argument"
                    | "block_initializer"
                    | "function_inner_block"
                    | "function_inner_attributes"
                    | "function_inner_attribute"
                    | "empty_statement"
                    | "array_length"
                    | "const_generic_parameter"
                    | "associated_constant"
                    | "tuple_struct_rest"
                    | "block_tail_return_expression"
                    | "block_tail_break_expression"
                    | "macro_type"
                    | "qualified_type"
                    | "qualified_expression"
                    | "full_range_expression"
                    | "prefix_range_expression"
                    | "condition_prefix_range_expression"
                    | "where_predicate"
                    | "higher_ranked_reference_type"
                    | "ref_binding_pattern"
                    | "nested_pattern_alternatives"
                    | "slice_pattern"
                    | "closure_expression"
                    | "condition_closure_expression"
                    | "cast_expression"
                    | "condition_cast_expression"
            ) || expected.starts_with("statement_")
                || (expected.starts_with("bare_match_") && expected != "bare_match_continuation")
                || expected.contains("bitwise_")
                || expected.ends_with("_trailing_cast")
            {
                assert_ne!(flags[symbol] & asast_abi::SYMBOL_NAMED, 0, "{expected}");
            }
        }
        assert!(tables.as_abi().production_count > 100);
    }
}
