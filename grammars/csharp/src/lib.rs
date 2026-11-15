//! C# raw-source grammar tables for the shared assembly parser.
//!
//! This crate is an in-progress syntax implementation. It does not claim
//! Tree-sitter parity. The lexer and parser preserve source bytes and spans.

use std::sync::OnceLock;

use asast_abi::Grammar;
use asast_grammar::{GrammarBuilder, OwnedGrammar, Regex};

/// Returns the common ABI inspection prefix of the process-lifetime tables.
pub fn grammar() -> &'static Grammar {
    owned_grammar().as_abi()
}

/// Returns the process-lifetime grammar owner, including any ambiguity tables.
pub fn owned_grammar() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(build)
}

fn build() -> OwnedGrammar {
    let mut b = GrammarBuilder::new();
    let ws = Regex::choice([Regex::bytes(b" \t\r\n"), Regex::literal("\u{feff}")]).one_or_more();
    b.skip("whitespace", ws);
    b.skip(
        "line_comment",
        Regex::sequence([
            Regex::literal("//"),
            Regex::choice([Regex::range(0x00, 0x09), Regex::range(0x0b, 0xff)]).zero_or_more(),
        ]),
    );
    let star = Regex::byte(b'*');
    b.skip(
        "block_comment",
        Regex::sequence([
            Regex::literal("/*"),
            Regex::choice([
                Regex::range(0x00, 0x29),
                Regex::range(0x2b, 0xff),
                Regex::sequence([
                    star.clone(),
                    Regex::range(0x00, 0x2e),
                    Regex::range(0x30, 0xff),
                ]),
            ])
            .zero_or_more(),
            star.clone().one_or_more(),
            Regex::byte(b'/'),
        ]),
    );

    let kw = |b: &mut GrammarBuilder, s: &str| b.terminal(s, Regex::literal(s), false);
    let punct = |b: &mut GrammarBuilder, s: &str| b.terminal(s, Regex::literal(s), false);
    let number = b.terminal("integer_literal", integer(), true);
    let string = b.terminal("string_literal", quoted(b'"'), true);
    let char_lit = b.terminal("character_literal", quoted(b'\''), true);
    let (
        k_using,
        k_namespace,
        k_class,
        k_interface,
        k_struct,
        k_record,
        k_enum,
        k_public,
        k_private,
        k_protected,
        k_internal,
        k_static,
        k_event,
        k_void,
        k_return,
        k_if,
        k_else,
        k_while,
        _k_for,
        k_foreach,
        k_in,
        k_var,
        k_new,
        k_this,
        k_base,
        k_true,
        k_false,
        k_null,
        k_throw,
        k_async,
        k_await,
        k_get,
        k_set,
        k_init,
        k_partial,
        k_abstract,
        k_sealed,
        k_override,
        k_virtual,
        k_readonly,
        k_const,
        _k_where,
        k_is,
        k_as,
        k_break,
        k_continue,
        _k_try,
        _k_catch,
        _k_finally,
        _k_switch,
        _k_case,
        _k_default,
        k_yield,
    ) = (
        kw(&mut b, "using"),
        kw(&mut b, "namespace"),
        kw(&mut b, "class"),
        kw(&mut b, "interface"),
        kw(&mut b, "struct"),
        kw(&mut b, "record"),
        kw(&mut b, "enum"),
        kw(&mut b, "public"),
        kw(&mut b, "private"),
        kw(&mut b, "protected"),
        kw(&mut b, "internal"),
        kw(&mut b, "static"),
        kw(&mut b, "event"),
        kw(&mut b, "void"),
        kw(&mut b, "return"),
        kw(&mut b, "if"),
        kw(&mut b, "else"),
        kw(&mut b, "while"),
        kw(&mut b, "for"),
        kw(&mut b, "foreach"),
        kw(&mut b, "in"),
        kw(&mut b, "var"),
        kw(&mut b, "new"),
        kw(&mut b, "this"),
        kw(&mut b, "base"),
        kw(&mut b, "true"),
        kw(&mut b, "false"),
        kw(&mut b, "null"),
        kw(&mut b, "throw"),
        kw(&mut b, "async"),
        kw(&mut b, "await"),
        kw(&mut b, "get"),
        kw(&mut b, "set"),
        kw(&mut b, "init"),
        kw(&mut b, "partial"),
        kw(&mut b, "abstract"),
        kw(&mut b, "sealed"),
        kw(&mut b, "override"),
        kw(&mut b, "virtual"),
        kw(&mut b, "readonly"),
        kw(&mut b, "const"),
        kw(&mut b, "where"),
        kw(&mut b, "is"),
        kw(&mut b, "as"),
        kw(&mut b, "break"),
        kw(&mut b, "continue"),
        kw(&mut b, "try"),
        kw(&mut b, "catch"),
        kw(&mut b, "finally"),
        kw(&mut b, "switch"),
        kw(&mut b, "case"),
        kw(&mut b, "default"),
        kw(&mut b, "yield"),
    );
    let (
        semi,
        dot,
        comma,
        colon,
        _scope,
        lp,
        rp,
        lb,
        rb,
        ls,
        rs,
        assign,
        plus,
        minus,
        star,
        slash,
        eq,
        neq,
        lt,
        gt,
        le,
        ge,
        k_and,
        k_or,
        bit_or,
        bang,
        question,
        question_dot,
        arrow,
        plusplus,
    ) = (
        punct(&mut b, ";"),
        punct(&mut b, "."),
        punct(&mut b, ","),
        punct(&mut b, ":"),
        punct(&mut b, "::"),
        punct(&mut b, "("),
        punct(&mut b, ")"),
        punct(&mut b, "{"),
        punct(&mut b, "}"),
        punct(&mut b, "["),
        punct(&mut b, "]"),
        punct(&mut b, "="),
        punct(&mut b, "+"),
        punct(&mut b, "-"),
        punct(&mut b, "*"),
        punct(&mut b, "/"),
        punct(&mut b, "=="),
        punct(&mut b, "!="),
        punct(&mut b, "<"),
        punct(&mut b, ">"),
        punct(&mut b, "<="),
        punct(&mut b, ">="),
        punct(&mut b, "&&"),
        punct(&mut b, "||"),
        punct(&mut b, "|"),
        punct(&mut b, "!"),
        punct(&mut b, "?"),
        punct(&mut b, "?."),
        punct(&mut b, "=>"),
        punct(&mut b, "++"),
    );
    let id = b.terminal("identifier", ident(), true);

    let file = b.nonterminal("compilation_unit", true);
    let usings = b.nonterminal("using_directives", false);
    let using_decl = b.nonterminal("using_directive", true);
    let name = b.nonterminal("qualified_name", true);
    let parts = b.nonterminal("name_tail", false);
    let declarations = b.nonterminal("declarations", false);
    let declaration = b.nonterminal("declaration", false);
    let attributes = b.nonterminal("attribute_sections", false);
    let attribute_section = b.nonterminal("attribute_section", true);
    let attribute_items = b.nonterminal("attributes", false);
    let attribute = b.nonterminal("attribute", true);
    let ns = b.nonterminal("namespace_declaration", true);
    let ns_items = b.nonterminal("namespace_members", false);
    let ty_decl = b.nonterminal("type_declaration", true);
    let mods = b.nonterminal("modifiers", false);
    let modifier = b.nonterminal("modifier", false);
    let generic = b.nonterminal("type_parameters", true);
    let generic_items = b.nonterminal("type_parameter_list", false);
    let bases = b.nonterminal("base_list", true);
    let base_items = b.nonterminal("base_types", false);
    let base_ty = b.nonterminal("base_type", true);
    let base_args = b.nonterminal("base_type_arguments", false);
    let class_body = b.nonterminal("class_body", true);
    let members = b.nonterminal("members", false);
    let member = b.nonterminal("member_declaration", false);
    let constructor = b.nonterminal("constructor_declaration", true);
    let method = b.nonterminal("method_declaration", true);
    let property = b.nonterminal("property_declaration", true);
    let accessors = b.nonterminal("accessor_list", true);
    let accessor_items = b.nonterminal("accessors", false);
    let accessor = b.nonterminal("accessor_declaration", true);
    let field = b.nonterminal("field_declaration", true);
    let event = b.nonterminal("event_declaration", true);
    let vars = b.nonterminal("variable_declarators", false);
    let var_decl = b.nonterminal("variable_declarator", true);
    let params = b.nonterminal("parameter_list", true);
    let param_items = b.nonterminal("parameters", false);
    let param = b.nonterminal("parameter", true);
    let ty = b.nonterminal("type", true);
    let nullable_ty = b.nonterminal("nullable_type", true);
    let member_ty = b.nonterminal("member_type", true);
    let nullable_member_ty = b.nonterminal("nullable_member_type", true);
    let stmt_block = b.nonterminal("block", true);
    let stmts = b.nonterminal("statements", false);
    let stmt = b.nonterminal("statement", false);
    let simple_stmt = b.nonterminal("simple_statement", false);
    let closed_stmt = b.nonterminal("closed_statement", false);
    let open_stmt = b.nonterminal("open_statement", false);
    let closed_if = b.nonterminal("if_statement", true);
    let open_if = b.nonterminal("open_if_statement", true);
    let expr_stmt = b.nonterminal("expression_statement", true);
    let local = b.nonterminal("local_declaration", true);
    let ret = b.nonterminal("return_statement", true);
    let throw_stmt = b.nonterminal("throw_statement", true);
    let jump_stmt = b.nonterminal("jump_statement", true);
    let condition = b.nonterminal("condition", true);
    let expr = b.nonterminal("expression", true);
    let assign_expr = b.nonterminal("assignment_expression", true);
    let lambda = b.nonterminal("lambda_expression", true);
    let conditional = b.nonterminal("conditional_expression", true);
    let logical_or = b.nonterminal("logical_or_expression", true);
    let logical_and = b.nonterminal("logical_and_expression", true);
    let bitwise_or = b.nonterminal("bitwise_or_expression", true);
    let equality = b.nonterminal("equality_expression", true);
    let relational = b.nonterminal("relational_expression", true);
    let additive = b.nonterminal("additive_expression", true);
    let multiplicative = b.nonterminal("multiplicative_expression", true);
    let unary = b.nonterminal("unary_expression", true);
    let postfix = b.nonterminal("postfix_expression", true);
    let conditional_access = b.nonterminal("conditional_access_expression", true);
    let primary = b.nonterminal("primary_expression", false);
    let args = b.nonterminal("argument_list", true);
    let arg_items = b.nonterminal("arguments", false);

    b.production(file, [usings, declarations]);
    b.production(usings, []);
    b.production(usings, [usings, using_decl]);
    b.production(using_decl, [k_using, name, semi]);
    b.production(name, [id, parts]);
    b.production(parts, []);
    b.production(parts, [dot, id, parts]);
    b.production(declarations, []);
    b.production(declarations, [declarations, declaration]);
    b.production(declaration, [attributes, ns]);
    b.production(declaration, [attributes, ty_decl]);
    b.production(attributes, []);
    b.production(attributes, [attributes, attribute_section]);
    b.production(attribute_section, [ls, attribute_items, rs]);
    b.production(attribute_items, [attribute]);
    b.production(attribute_items, [attribute_items, comma, attribute]);
    b.production(attribute, [name]);
    b.production(attribute, [name, args]);
    b.production(ns, [k_namespace, name, lb, usings, ns_items, rb]);
    b.production(ns_items, []);
    b.production(ns_items, [ns_items, declaration]);

    b.production(mods, []);
    b.production(mods, [mods, modifier]);
    for m in [
        k_public,
        k_private,
        k_protected,
        k_internal,
        k_static,
        k_partial,
        k_abstract,
        k_sealed,
        k_readonly,
        k_const,
        k_override,
        k_virtual,
        k_async,
    ] {
        b.production(modifier, [m]);
    }
    b.production(ty_decl, [mods, k_class, id, generic, bases, class_body]);
    b.production(ty_decl, [mods, k_interface, id, generic, bases, class_body]);
    b.production(ty_decl, [mods, k_struct, id, generic, bases, class_body]);
    b.production(ty_decl, [mods, k_record, id, generic, bases, class_body]);
    b.production(ty_decl, [mods, k_enum, id, lb, vars, rb]);
    b.production(generic, []);
    b.production(generic, [lt, generic_items, gt]);
    b.production(generic_items, [id]);
    b.production(generic_items, [generic_items, comma, id]);
    b.production(bases, []);
    b.production(bases, [colon, base_items]);
    b.production(base_items, [base_ty]);
    b.production(base_items, [base_items, comma, base_ty]);
    b.production(base_ty, [name]);
    b.production(base_ty, [name, lt, base_args, gt]);
    b.production(base_args, [base_ty]);
    b.production(base_args, [base_args, comma, base_ty]);
    b.production(class_body, [lb, rb]);
    b.production(class_body, [lb, members, rb]);
    b.production(members, [member]);
    b.production(members, [members, member]);
    b.production(member, [method]);
    b.production(member, [constructor]);
    b.production(member, [property]);
    b.production(member, [field]);
    b.production(member, [event]);
    b.production(member, [ty_decl]);
    b.production(constructor, [mods, id, params, stmt_block]);
    b.production(method, [mods, member_ty, id, generic, params, stmt_block]);
    b.production(method, [mods, member_ty, id, generic, params, semi]);
    b.production(property, [mods, member_ty, id, accessors]);
    b.production(accessors, [lb, accessor_items, rb]);
    b.production(accessor_items, [accessor]);
    b.production(accessor_items, [accessor_items, accessor]);
    b.production(accessor, [k_get, semi]);
    b.production(accessor, [k_set, semi]);
    b.production(accessor, [k_init, semi]);
    b.production(accessor, [k_get, stmt_block]);
    b.production(accessor, [k_set, stmt_block]);
    b.production(accessor, [k_init, stmt_block]);
    b.production(field, [mods, member_ty, vars, semi]);
    b.production(vars, [var_decl]);
    b.production(vars, [vars, comma, var_decl]);
    b.production(event, [mods, k_event, member_ty, vars, semi]);
    b.production(var_decl, [id]);
    b.production(var_decl, [id, assign, expr]);
    b.production(params, [lp, rp]);
    b.production(params, [lp, param_items, rp]);
    b.production(param_items, [param]);
    b.production(param_items, [param_items, comma, param]);
    b.production(param, [ty, id]);
    b.production(param, [ty, id, assign, expr]);
    b.production(param, [nullable_ty, id]);
    b.production(param, [nullable_ty, id, assign, expr]);
    b.production(ty, [k_void]);
    let type_identifier_rule = b.production_id(ty, [id]);
    b.production(ty, [ty, ls, rs]);
    b.production(nullable_ty, [ty, question]);
    b.production(member_ty, [k_void]);
    b.production(member_ty, [name]);
    b.production(member_ty, [nullable_member_ty]);
    b.production(member_ty, [member_ty, ls, rs]);
    b.production(nullable_member_ty, [name, question]);

    b.production(stmt_block, [lb, stmts, rb]);
    b.production(stmts, []);
    b.production(stmts, [stmts, stmt]);
    b.production(stmt, [closed_stmt]);
    b.production(stmt, [open_stmt]);
    for simple in [stmt_block, expr_stmt, local, ret, throw_stmt, jump_stmt] {
        b.production(simple_stmt, [simple]);
    }
    b.production(closed_stmt, [simple_stmt]);
    b.production(expr_stmt, [expr, semi]);
    b.production(local, [k_var, id, assign, expr, semi]);
    b.production(local, [ty, id, assign, expr, semi]);
    b.production(local, [nullable_ty, id, assign, expr, semi]);
    b.production(ret, [k_return, semi]);
    b.production(ret, [k_return, expr, semi]);
    b.production(throw_stmt, [k_throw, expr, semi]);
    b.production(jump_stmt, [k_break, semi]);
    b.production(jump_stmt, [k_continue, semi]);
    b.production(jump_stmt, [k_yield, k_return, expr, semi]);
    b.production(
        closed_if,
        [k_if, lp, condition, rp, closed_stmt, k_else, closed_stmt],
    );
    b.production(open_if, [k_if, lp, condition, rp, stmt]);
    b.production(
        open_if,
        [k_if, lp, condition, rp, closed_stmt, k_else, open_stmt],
    );
    b.production(closed_stmt, [closed_if]);
    b.production(open_stmt, [open_if]);
    b.production(closed_stmt, [k_while, lp, condition, rp, closed_stmt]);
    b.production(open_stmt, [k_while, lp, condition, rp, open_stmt]);
    b.production(
        closed_stmt,
        [k_foreach, lp, ty, id, k_in, expr, rp, closed_stmt],
    );
    b.production(
        open_stmt,
        [k_foreach, lp, ty, id, k_in, expr, rp, open_stmt],
    );
    b.production(condition, [expr]);
    b.production(expr, [assign_expr]);
    b.production(assign_expr, [conditional]);
    b.production(assign_expr, [postfix, assign, assign_expr]);
    b.production(assign_expr, [lambda]);
    b.production(lambda, [id, arrow, expr]);
    b.production(lambda, [params, arrow, expr]);
    b.production(conditional, [logical_or]);
    b.production(
        conditional,
        [logical_or, question, expr, colon, conditional],
    );
    b.production(logical_or, [logical_and]);
    b.production(logical_or, [logical_or, k_or, logical_and]);
    b.production(logical_and, [bitwise_or]);
    b.production(logical_and, [logical_and, k_and, bitwise_or]);
    b.production(bitwise_or, [equality]);
    b.production(bitwise_or, [bitwise_or, bit_or, equality]);
    b.production(equality, [relational]);
    b.production(equality, [equality, eq, relational]);
    b.production(equality, [equality, neq, relational]);
    b.production(relational, [additive]);
    b.production(relational, [relational, lt, additive]);
    b.production(relational, [relational, gt, additive]);
    b.production(relational, [relational, le, additive]);
    b.production(relational, [relational, ge, additive]);
    b.production(relational, [relational, k_is, ty]);
    b.production(relational, [relational, k_as, ty]);
    b.production(additive, [multiplicative]);
    b.production(additive, [additive, plus, multiplicative]);
    b.production(additive, [additive, minus, multiplicative]);
    b.production(multiplicative, [unary]);
    b.production(multiplicative, [multiplicative, star, unary]);
    b.production(multiplicative, [multiplicative, slash, unary]);
    b.production(unary, [postfix]);
    b.production(unary, [bang, unary]);
    b.production(unary, [minus, unary]);
    b.production(unary, [plus, unary]);
    b.production(unary, [k_await, unary]);
    b.production(postfix, [primary]);
    b.production(postfix, [postfix, dot, id]);
    b.production(postfix, [conditional_access]);
    b.production(conditional_access, [postfix, question_dot, id]);
    b.production(postfix, [postfix, args]);
    b.production(postfix, [postfix, plusplus]);
    let primary_identifier_rule = b.production_id(primary, [id]);
    b.allow_conflict(type_identifier_rule, primary_identifier_rule, question);
    for x in [
        number, string, char_lit, k_true, k_false, k_null, k_this, k_base,
    ] {
        b.production(primary, [x]);
    }
    b.production(primary, [lp, expr, rp]);
    b.production(primary, [k_new, ty, args]);
    b.production(args, [lp, rp]);
    b.production(args, [lp, arg_items, rp]);
    b.production(arg_items, [expr]);
    b.production(arg_items, [arg_items, comma, expr]);

    b.start(file);
    b.compile().expect("C# grammar tables compile")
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

fn integer() -> Regex {
    Regex::sequence([
        Regex::range(b'0', b'9').one_or_more(),
        Regex::choice([
            Regex::range(b'0', b'9'),
            Regex::range(b'a', b'f'),
            Regex::range(b'A', b'F'),
            Regex::byte(b'_'),
        ])
        .zero_or_more(),
    ])
}

fn quoted(delimiter: u8) -> Regex {
    let escaped = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::choice([Regex::range(0x00, 0xff)]),
    ]);
    Regex::sequence([
        Regex::byte(delimiter),
        Regex::choice([
            escaped,
            Regex::choice([
                Regex::range(0x20, delimiter.saturating_sub(1)),
                Regex::range(delimiter.saturating_add(1), 0xff),
            ]),
        ])
        .zero_or_more(),
        Regex::byte(delimiter),
    ])
}

#[cfg(test)]
mod tests;
