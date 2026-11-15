//! Java syntax grammar built with the shared assembly grammar compiler.

use std::sync::OnceLock;

use asast_abi::Grammar;
use asast_grammar::{GrammarBuilder, OwnedGrammar, Regex};

pub fn grammar() -> &'static Grammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(build).as_abi()
}

#[allow(unused_variables)]
fn build() -> OwnedGrammar {
    let mut b = GrammarBuilder::new();
    b.limits(asast_grammar::Limits {
        max_lr_states: 65_536,
        max_lr_items: 24_000_000,
        max_table_entries: 33_554_432,
        ..asast_grammar::Limits::default()
    });
    let punct = |b: &mut GrammarBuilder, s: &'static str| b.terminal(s, Regex::literal(s), false);
    let (
        lp,
        rp,
        lb,
        rb,
        lc,
        rc,
        array_dims,
        semi,
        comma,
        dot,
        colon,
        question,
        at,
        arrow,
        method_ref,
    ) = (
        punct(&mut b, "("),
        punct(&mut b, ")"),
        punct(&mut b, "["),
        punct(&mut b, "]"),
        punct(&mut b, "{"),
        punct(&mut b, "}"),
        punct(&mut b, "[]"),
        punct(&mut b, ";"),
        punct(&mut b, ","),
        punct(&mut b, "."),
        punct(&mut b, ":"),
        punct(&mut b, "?"),
        punct(&mut b, "@"),
        punct(&mut b, "->"),
        punct(&mut b, "::"),
    );
    let op = |b: &mut GrammarBuilder, s: &'static str| b.terminal(s, Regex::literal(s), false);
    let shl = op(&mut b, "<<");
    let shr = op(&mut b, ">>");
    let ushr = op(&mut b, ">>>");
    let (
        assign,
        plus,
        minus,
        star,
        slash,
        percent,
        bang,
        tilde,
        amp,
        pipe,
        caret,
        lt,
        gt,
        le,
        ge,
        eq,
        ne,
        andand,
        oror,
        inc,
        dec,
        plus_eq,
        minus_eq,
        ellipsis,
    ) = (
        op(&mut b, "="),
        op(&mut b, "+"),
        op(&mut b, "-"),
        op(&mut b, "*"),
        op(&mut b, "/"),
        op(&mut b, "%"),
        op(&mut b, "!"),
        op(&mut b, "~"),
        op(&mut b, "&"),
        op(&mut b, "|"),
        op(&mut b, "^"),
        op(&mut b, "<"),
        op(&mut b, ">"),
        op(&mut b, "<="),
        op(&mut b, ">="),
        op(&mut b, "=="),
        op(&mut b, "!="),
        op(&mut b, "&&"),
        op(&mut b, "||"),
        op(&mut b, "++"),
        op(&mut b, "--"),
        op(&mut b, "+="),
        op(&mut b, "-="),
        op(&mut b, "..."),
    );
    let kw = |b: &mut GrammarBuilder, s: &'static str| b.terminal(s, Regex::literal(s), true);
    let (
        k_package,
        k_import,
        static_kw,
        _as_kw,
        k_class,
        k_interface,
        enum_kw,
        record_kw,
        extends,
        implements,
        k_throws,
        public,
        protected,
        private,
        abstract_kw,
        final_kw,
        native,
        synchronized,
        transient,
        volatile,
        strictfp,
        void_kw,
        boolean,
        byte,
        short,
        int,
        long,
        char,
        float,
        double,
        new_kw,
        this_kw,
        super_kw,
        return_kw,
        throw_kw,
        if_kw,
        else_kw,
        while_kw,
        do_kw,
        for_kw,
        break_kw,
        continue_kw,
        switch_kw,
        case_kw,
        default_kw,
        try_kw,
        catch_kw,
        finally_kw,
        instanceof_kw,
        true_kw,
        false_kw,
        null_kw,
        var_kw,
        _yield_kw,
    ) = (
        kw(&mut b, "package"),
        kw(&mut b, "import"),
        kw(&mut b, "static"),
        kw(&mut b, "as"),
        kw(&mut b, "class"),
        kw(&mut b, "interface"),
        kw(&mut b, "enum"),
        kw(&mut b, "record"),
        kw(&mut b, "extends"),
        kw(&mut b, "implements"),
        kw(&mut b, "throws"),
        kw(&mut b, "public"),
        kw(&mut b, "protected"),
        kw(&mut b, "private"),
        kw(&mut b, "abstract"),
        kw(&mut b, "final"),
        kw(&mut b, "native"),
        kw(&mut b, "synchronized"),
        kw(&mut b, "transient"),
        kw(&mut b, "volatile"),
        kw(&mut b, "strictfp"),
        kw(&mut b, "void"),
        kw(&mut b, "boolean"),
        kw(&mut b, "byte"),
        kw(&mut b, "short"),
        kw(&mut b, "int"),
        kw(&mut b, "long"),
        kw(&mut b, "char"),
        kw(&mut b, "float"),
        kw(&mut b, "double"),
        kw(&mut b, "new"),
        kw(&mut b, "this"),
        kw(&mut b, "super"),
        kw(&mut b, "return"),
        kw(&mut b, "throw"),
        kw(&mut b, "if"),
        kw(&mut b, "else"),
        kw(&mut b, "while"),
        kw(&mut b, "do"),
        kw(&mut b, "for"),
        kw(&mut b, "break"),
        kw(&mut b, "continue"),
        kw(&mut b, "switch"),
        kw(&mut b, "case"),
        kw(&mut b, "default"),
        kw(&mut b, "try"),
        kw(&mut b, "catch"),
        kw(&mut b, "finally"),
        kw(&mut b, "instanceof"),
        kw(&mut b, "true"),
        kw(&mut b, "false"),
        kw(&mut b, "null"),
        kw(&mut b, "var"),
        kw(&mut b, "yield"),
    );
    let id = b.terminal("identifier", identifier(), true);
    let number = b.terminal("number_literal", number(), true);
    let string = b.terminal("string_literal", quoted(b'"', true), true);
    let character = b.terminal("character_literal", quoted(b'\'', false), true);
    let line_comment = Regex::sequence([
        Regex::bytes(b"//"),
        Regex::choice([Regex::range(0x20, 0xff), Regex::bytes(b"\t")]).zero_or_more(),
    ]);
    let not_star = Regex::choice([Regex::range(0, b'*' - 1), Regex::range(b'*' + 1, 0xff)]);
    let not_slash = Regex::choice([Regex::range(0, b'/' - 1), Regex::range(b'/' + 1, 0xff)]);
    let block_comment = Regex::sequence([
        Regex::bytes(b"/*"),
        Regex::choice([
            not_star.clone(),
            Regex::sequence([Regex::byte(b'*').one_or_more(), not_slash]),
        ])
        .zero_or_more(),
        Regex::byte(b'*').one_or_more(),
        Regex::byte(b'/'),
    ]);
    b.skip("whitespace", Regex::bytes(b" \t\r\n\x0c").one_or_more());
    b.skip("line_comment", line_comment);
    b.skip("block_comment", block_comment);

    let nt = |b: &mut GrammarBuilder, s: &'static str| b.nonterminal(s, true);
    let (
        unit,
        items,
        item,
        package_decl,
        import_decl,
        qualified,
        name,
        modifiers,
        modifier,
        annotation,
        annotation_args,
        annotation_element,
        annotation_array_values,
        types,
        type_params,
        type_param,
        type_args,
        type_arguments,
        type_argument,
        ty,
        primitive,
        param_list,
        param,
        throws_list,
        members,
        member,
        annotation_members,
        annotation_member,
        field_decls,
        field_decl,
        method_decl,
        constructor_decl,
        class_decl,
        interface_decl,
        annotation_type_decl,
        enum_decl,
        record_decl,
        block,
        stmts,
        stmt,
        root_if_statement,
        local_decl,
        expr,
        assignment,
        conditional,
        additive,
        multiplicative,
        unary,
        postfix,
        primary,
        args,
        arg_list,
        lambda,
        for_init,
        for_update,
        switch_body,
    ) = (
        nt(&mut b, "compilation_unit"),
        nt(&mut b, "type_declarations"),
        nt(&mut b, "type_declaration"),
        nt(&mut b, "package_declaration"),
        nt(&mut b, "import_declaration"),
        nt(&mut b, "qualified_name"),
        nt(&mut b, "name"),
        nt(&mut b, "modifiers"),
        nt(&mut b, "modifier"),
        nt(&mut b, "annotation"),
        nt(&mut b, "annotation_arguments"),
        nt(&mut b, "annotation_element"),
        nt(&mut b, "annotation_array_values"),
        nt(&mut b, "type_list"),
        nt(&mut b, "type_parameters"),
        nt(&mut b, "type_parameter"),
        nt(&mut b, "type_arguments"),
        nt(&mut b, "type_argument_list"),
        nt(&mut b, "type_argument"),
        nt(&mut b, "type"),
        nt(&mut b, "primitive_type"),
        nt(&mut b, "parameters"),
        nt(&mut b, "parameter"),
        nt(&mut b, "throws_list"),
        nt(&mut b, "class_body"),
        nt(&mut b, "class_member"),
        nt(&mut b, "annotation_members"),
        nt(&mut b, "annotation_member"),
        nt(&mut b, "field_declarations"),
        nt(&mut b, "field_declaration"),
        nt(&mut b, "method_declaration"),
        nt(&mut b, "constructor_declaration"),
        nt(&mut b, "class_declaration"),
        nt(&mut b, "interface_declaration"),
        nt(&mut b, "annotation_type_declaration"),
        nt(&mut b, "enum_declaration"),
        nt(&mut b, "record_declaration"),
        nt(&mut b, "block"),
        nt(&mut b, "statements"),
        nt(&mut b, "statement"),
        nt(&mut b, "root_if_statement"),
        nt(&mut b, "local_declaration"),
        nt(&mut b, "expression"),
        nt(&mut b, "assignment_expression"),
        nt(&mut b, "conditional_expression"),
        nt(&mut b, "additive_expression"),
        nt(&mut b, "multiplicative_expression"),
        nt(&mut b, "unary_expression"),
        nt(&mut b, "postfix_expression"),
        nt(&mut b, "primary_expression"),
        nt(&mut b, "arguments"),
        nt(&mut b, "argument_list"),
        nt(&mut b, "lambda_expression"),
        nt(&mut b, "for_initializer"),
        nt(&mut b, "for_update"),
        nt(&mut b, "switch_body"),
    );

    b.production(unit, [items]);
    b.production(items, []);
    b.production(items, [items, package_decl]);
    b.production(items, [items, import_decl]);
    b.production(items, [items, item]);
    b.production(items, [items, stmt]);
    b.production(items, [items, root_if_statement]);
    b.production(items, [items, method_decl]);
    b.production(package_decl, [k_package, qualified, semi]);
    b.production(import_decl, [k_import, qualified, semi]);
    b.production(import_decl, [k_import, static_kw, qualified, semi]);
    b.production(qualified, [id]);
    b.production(qualified, [qualified, dot, id]);
    b.production(qualified, [qualified, dot, star]);
    b.production(name, [id]);
    b.production(name, [name, dot, id]);
    for s in [
        public,
        protected,
        private,
        abstract_kw,
        final_kw,
        static_kw,
        native,
        synchronized,
        transient,
        volatile,
        strictfp,
    ] {
        b.production(modifier, [s]);
    }
    b.production(modifiers, []);
    b.production(modifiers, [modifiers, modifier]);
    b.production(modifiers, [modifiers, annotation]);
    b.production(annotation, [at, qualified]);
    b.production(annotation, [at, qualified, annotation_args]);
    b.production(annotation_args, [lp, rp]);
    b.production(annotation_args, [lp, expr, rp]);
    b.production(annotation_args, [lp, lc, annotation_array_values, rc, rp]);
    b.production(annotation_array_values, []);
    b.production(annotation_array_values, [arg_list]);
    b.production(annotation_array_values, [arg_list, comma]);
    b.production(item, [modifiers, class_decl]);
    b.production(item, [modifiers, interface_decl]);
    b.production(item, [modifiers, annotation_type_decl]);
    b.production(item, [modifiers, enum_decl]);
    b.production(item, [modifiers, record_decl]);
    b.production(class_decl, [k_class, id, lc, members, rc]);
    b.production(class_decl, [k_class, id, type_params, lc, members, rc]);
    b.production(
        class_decl,
        [k_class, id, extends, qualified, lc, members, rc],
    );
    b.production(
        class_decl,
        [k_class, id, implements, types, lc, members, rc],
    );
    b.production(
        class_decl,
        [
            k_class, id, extends, qualified, implements, types, lc, members, rc,
        ],
    );
    b.production(interface_decl, [k_interface, id, lc, members, rc]);
    b.production(
        annotation_type_decl,
        [at, k_interface, id, lc, annotation_members, rc],
    );
    b.production(
        interface_decl,
        [k_interface, id, type_params, lc, members, rc],
    );
    b.production(
        interface_decl,
        [k_interface, id, extends, types, lc, members, rc],
    );
    b.production(enum_decl, [enum_kw, id, lc, rc]);
    b.production(enum_decl, [enum_kw, id, lc, field_decls, rc]);
    b.production(field_decls, [id]);
    b.production(field_decls, [field_decls, comma, id]);
    b.production(record_decl, [record_kw, id, lp, rp, lc, members, rc]);
    b.production(
        record_decl,
        [record_kw, id, lp, param_list, rp, lc, members, rc],
    );
    b.production(members, []);
    b.production(members, [members, member]);
    b.production(annotation_members, []);
    b.production(annotation_members, [annotation_members, annotation_member]);
    b.production(annotation_member, [modifiers, annotation_element]);
    b.production(annotation_member, [modifiers, field_decl]);
    b.production(annotation_member, [item]);
    b.production(annotation_member, [semi]);
    b.production(member, [modifiers, field_decl]);
    b.production(member, [modifiers, method_decl]);
    b.production(member, [modifiers, constructor_decl]);
    b.production(member, [item]);
    b.production(member, [semi]);
    b.production(field_decl, [ty, id, semi]);
    b.production(field_decl, [ty, id, assign, expr, semi]);
    b.production(annotation_element, [ty, id, lp, rp, semi]);
    b.production(annotation_element, [ty, id, lp, rp, default_kw, expr, semi]);
    b.production(
        annotation_element,
        [
            ty,
            id,
            lp,
            rp,
            default_kw,
            lc,
            annotation_array_values,
            rc,
            semi,
        ],
    );
    b.production(method_decl, [ty, id, lp, rp, semi]);
    b.production(method_decl, [ty, id, lp, param_list, rp, semi]);
    b.production(method_decl, [ty, id, lp, param_list, rp, block]);
    b.production(method_decl, [void_kw, id, lp, rp, semi]);
    b.production(method_decl, [void_kw, id, lp, param_list, rp, semi]);
    b.production(method_decl, [void_kw, id, lp, rp, block]);
    b.production(method_decl, [void_kw, id, lp, param_list, rp, block]);
    b.production(
        method_decl,
        [ty, id, type_params, lp, param_list, rp, block],
    );
    b.production(
        method_decl,
        [ty, id, lp, param_list, rp, throws_list, block],
    );
    b.production(method_decl, [void_kw, id, lp, rp, throws_list, block]);
    b.production(
        method_decl,
        [void_kw, id, lp, param_list, rp, throws_list, block],
    );
    b.production(throws_list, [k_throws, qualified]);
    b.production(throws_list, [throws_list, comma, qualified]);
    b.production(constructor_decl, [id, lp, rp, block]);
    b.production(constructor_decl, [id, lp, param_list, rp, block]);
    b.production(type_params, [lt, type_param, gt]);
    b.production(type_param, [id]);
    b.production(type_param, [id, extends, qualified]);
    b.production(types, [ty]);
    b.production(types, [types, comma, ty]);
    b.production(type_args, [lt, type_arguments, gt]);
    b.production(type_arguments, [type_argument]);
    b.production(type_arguments, [type_arguments, comma, type_argument]);
    b.production(type_argument, [ty]);
    b.production(type_argument, [question]);
    b.production(type_argument, [question, extends, ty]);
    b.production(type_argument, [question, super_kw, ty]);
    b.production(ty, [primitive]);
    b.production(ty, [qualified]);
    b.production(ty, [qualified, type_args]);
    b.production(ty, [ty, array_dims]);
    for s in [boolean, byte, short, int, long, char, float, double] {
        b.production(primitive, [s]);
    }
    b.production(param_list, [param]);
    b.production(param_list, [param_list, comma, param]);
    b.production(param, [ty, id]);
    b.production(param, [final_kw, ty, id]);
    b.production(param, [ty, ellipsis, id]);
    b.production(block, [lc, rc]);
    b.production(block, [lc, stmts, rc]);
    b.production(stmts, [stmt]);
    b.production(stmts, [stmts, stmt]);
    b.production(stmt, [block]);
    b.production(stmt, [semi]);
    b.production(stmt, [expr, semi]);
    b.production(stmt, [local_decl, semi]);
    b.production(stmt, [this_kw, lp, args, rp, semi]);
    b.production(stmt, [super_kw, lp, args, rp, semi]);
    b.production(stmt, [return_kw, semi]);
    b.production(stmt, [return_kw, expr, semi]);
    b.production(stmt, [throw_kw, expr, semi]);
    b.production(stmt, [if_kw, lp, expr, rp, stmt, else_kw, stmt]);
    b.production(root_if_statement, [if_kw, lp, expr, rp, stmt]);
    b.production(stmt, [while_kw, lp, expr, rp, stmt]);
    b.production(stmt, [do_kw, stmt, while_kw, lp, expr, rp, semi]);
    b.production(stmt, [for_kw, lp, semi, semi, rp, stmt]);
    b.production(stmt, [for_kw, lp, for_init, rp, stmt]);
    b.production(
        stmt,
        [for_kw, lp, for_init, semi, expr, semi, for_update, rp, stmt],
    );
    b.production(stmt, [break_kw, semi]);
    b.production(stmt, [continue_kw, semi]);
    b.production(stmt, [try_kw, block, finally_kw, block]);
    b.production(stmt, [try_kw, block]);
    b.production(stmt, [try_kw, block, catch_kw, lp, ty, id, rp, block]);
    b.production(stmt, [switch_kw, lp, expr, rp, switch_body]);
    b.production(switch_body, [lc, rc]);
    b.production(switch_body, [lc, stmts, rc]);
    b.production(stmt, [case_kw, expr, colon]);
    b.production(stmt, [default_kw, colon]);
    b.production(local_decl, [ty, id]);
    b.production(local_decl, [ty, id, assign, expr]);
    b.production(local_decl, [var_kw, id, assign, expr]);
    b.production(for_init, [local_decl]);
    b.production(for_init, [expr]);
    b.production(for_init, [ty, id, colon, expr]);
    b.production(for_update, [expr]);
    b.production(expr, [assignment]);
    b.production(assignment, [conditional]);
    b.production(assignment, [conditional, assign, assignment]);
    b.production(assignment, [lambda]);
    b.production(conditional, [additive]);
    b.production(additive, [multiplicative]);
    b.production(additive, [additive, plus, multiplicative]);
    b.production(additive, [additive, minus, multiplicative]);
    b.production(multiplicative, [unary]);
    b.production(multiplicative, [multiplicative, star, unary]);
    b.production(multiplicative, [multiplicative, slash, unary]);
    b.production(multiplicative, [multiplicative, percent, unary]);
    b.production(unary, [postfix]);
    for s in [bang, tilde, inc, dec] {
        b.production(unary, [s, unary]);
    }
    b.production(postfix, [primary]);
    b.production(postfix, [qualified]);

    b.production(primary, [this_kw]);
    b.production(primary, [super_kw]);
    b.production(primary, [number]);
    b.production(primary, [string]);
    b.production(primary, [character]);
    b.production(primary, [true_kw]);
    b.production(primary, [false_kw]);
    b.production(primary, [null_kw]);
    b.production(primary, [qualified, dot, k_class]);
    b.production(primary, [lp, expr, rp]);
    b.production(primary, [new_kw, ty, lp, args, rp]);
    b.production(primary, [new_kw, ty, lb, expr, rb]);
    b.production(args, []);
    b.production(args, [arg_list]);
    b.production(arg_list, [expr]);
    b.production(arg_list, [arg_list, comma, expr]);
    b.production(lambda, [id, arrow, expr]);
    b.start(unit);
    b.compile().expect("Java grammar tables must compile")
}

fn identifier() -> Regex {
    let first = Regex::choice([
        Regex::range(b'a', b'z'),
        Regex::range(b'A', b'Z'),
        Regex::byte(b'_'),
        Regex::byte(b'$'),
    ]);
    let rest = Regex::choice([first.clone(), Regex::range(b'0', b'9')]);
    Regex::sequence([first, rest.zero_or_more()])
}
fn quoted(q: u8, is_string: bool) -> Regex {
    let mut ranges = Vec::new();
    let mut start = 0x20u8;
    for byte in 0x20u8..=0xff {
        if [q, b'\\', b'\n', b'\r'].contains(&byte) {
            if start < byte {
                ranges.push(Regex::range(start, byte - 1));
            }
            start = byte.saturating_add(1);
        }
    }
    ranges.push(Regex::range(start, 0xff));
    let normal = Regex::choice(ranges);
    let hex = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let escape = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::choice([
            Regex::bytes(b"\"'\\bfnrt"),
            Regex::sequence([Regex::byte(b'u'), hex.repeat(4, Some(4))]),
            Regex::sequence([
                Regex::range(b'0', b'7'),
                Regex::range(b'0', b'7').optional(),
                Regex::range(b'0', b'7').optional(),
            ]),
        ]),
    ]);
    let content = Regex::choice([normal, escape]);
    Regex::sequence([
        Regex::byte(q),
        content.repeat(usize::from(!is_string), None),
        Regex::byte(q),
    ])
}
fn number() -> Regex {
    let digit = Regex::range(b'0', b'9');
    let decimal_digits = Regex::sequence([
        digit.clone(),
        Regex::choice([digit.clone(), Regex::byte(b'_')]).zero_or_more(),
    ]);
    let hex_digit = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let hex_digits = Regex::sequence([
        hex_digit.clone(),
        Regex::choice([hex_digit.clone(), Regex::byte(b'_')]).zero_or_more(),
    ]);
    let binary_digit = Regex::bytes(b"01");
    let binary_digits = Regex::sequence([
        binary_digit.clone(),
        Regex::choice([binary_digit, Regex::byte(b'_')]).zero_or_more(),
    ]);
    let exponent = Regex::sequence([
        Regex::bytes(b"eE"),
        Regex::bytes(b"+-").optional(),
        decimal_digits.clone(),
    ]);
    let decimal_float = Regex::sequence([
        decimal_digits.clone(),
        Regex::sequence([Regex::byte(b'.'), decimal_digits.clone()]).optional(),
        exponent.optional(),
        Regex::bytes(b"fFdD").optional(),
    ]);
    let hexadecimal = Regex::sequence([
        Regex::byte(b'0'),
        Regex::bytes(b"xX"),
        hex_digits,
        Regex::bytes(b"lL").optional(),
    ]);
    let binary = Regex::sequence([
        Regex::byte(b'0'),
        Regex::bytes(b"bB"),
        binary_digits,
        Regex::bytes(b"lL").optional(),
    ]);
    Regex::choice([
        hexadecimal,
        binary,
        decimal_float,
        Regex::sequence([decimal_digits, Regex::bytes(b"lL").optional()]),
    ])
}

#[cfg(test)]
mod tests;
