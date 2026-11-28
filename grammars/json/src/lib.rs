//! Standard JSON tables for the assembly AST engine.
//!
//! The byte lexer rejects control bytes and invalid string escapes. Unicode
//! escapes contain exactly four hexadecimal digits. The host validates source
//! UTF-8. The grammar permits JSON escape syntax without decoding strings.
//! `document` is the named root. Punctuation is unnamed. Containers, lists,
//! pairs, values, strings, numbers, and keywords are named.

use std::sync::OnceLock;

use ironoak_abi::Grammar;
use ironoak_grammar::{GrammarBuilder, OwnedGrammar, Regex};

/// Returns tables that remain valid for the life of the process.
pub fn grammar() -> &'static Grammar {
    tables().as_abi()
}

/// Returns owned compiled JSON grammar tables.
pub fn tables() -> &'static OwnedGrammar {
    static TABLES: OnceLock<OwnedGrammar> = OnceLock::new();
    TABLES.get_or_init(build)
}

/// Publishes the version 1 immutable grammar ABI for dynamic hosts.
#[unsafe(no_mangle)]
pub extern "C" fn ironoak_grammar_v1() -> *const Grammar {
    grammar()
}

fn build() -> OwnedGrammar {
    let mut builder = GrammarBuilder::new();
    let left_brace = builder.terminal("{", Regex::byte(b'{'), false);
    let right_brace = builder.terminal("}", Regex::byte(b'}'), false);
    let left_bracket = builder.terminal("[", Regex::byte(b'['), false);
    let right_bracket = builder.terminal("]", Regex::byte(b']'), false);
    let colon = builder.terminal(":", Regex::byte(b':'), false);
    let comma = builder.terminal(",", Regex::byte(b','), false);
    let string = builder.terminal("string", string_pattern(), true);
    let number = builder.terminal("number", number_pattern(), true);
    let true_token = builder.terminal("true", Regex::literal("true"), true);
    let false_token = builder.terminal("false", Regex::literal("false"), true);
    let null = builder.terminal("null", Regex::literal("null"), true);
    builder.skip("whitespace", Regex::bytes(b" \t\r\n").one_or_more());

    let document = builder.nonterminal("document", true);
    let object = builder.nonterminal("object", true);
    let members = builder.nonterminal("members", true);
    let pair = builder.nonterminal("pair", true);
    let array = builder.nonterminal("array", true);
    let elements = builder.nonterminal("elements", true);
    let value = builder.nonterminal("value", true);

    builder.production(document, [value]);
    builder.production(object, [left_brace, right_brace]);
    builder.production(object, [left_brace, members, right_brace]);
    builder.production(members, [pair]);
    builder.production(members, [members, comma, pair]);
    builder.production(pair, [string, colon, value]);
    builder.production(array, [left_bracket, right_bracket]);
    builder.production(array, [left_bracket, elements, right_bracket]);
    builder.production(elements, [value]);
    builder.production(elements, [elements, comma, value]);
    for symbol in [object, array, string, number, true_token, false_token, null] {
        builder.production(value, [symbol]);
    }
    builder.start(document);
    builder
        .compile()
        .expect("the built-in JSON grammar must compile")
}

fn string_pattern() -> Regex {
    let hex = Regex::choice([
        Regex::range(b'0', b'9'),
        Regex::range(b'a', b'f'),
        Regex::range(b'A', b'F'),
    ]);
    let escape = Regex::sequence([
        Regex::byte(b'\\'),
        Regex::choice([
            Regex::bytes(b"\"\\/bfnrt"),
            Regex::sequence([Regex::byte(b'u'), hex.repeat(4, Some(4))]),
        ]),
    ]);
    let unescaped = Regex::choice([
        Regex::range(0x20, 0x21),
        Regex::range(0x23, 0x5b),
        Regex::range(0x5d, 0xff),
    ]);
    Regex::sequence([
        Regex::byte(b'"'),
        Regex::choice([unescaped, escape]).zero_or_more(),
        Regex::byte(b'"'),
    ])
}

fn number_pattern() -> Regex {
    let digit = Regex::range(b'0', b'9');
    let integer = Regex::choice([
        Regex::byte(b'0'),
        Regex::sequence([Regex::range(b'1', b'9'), digit.clone().zero_or_more()]),
    ]);
    let fraction = Regex::sequence([Regex::byte(b'.'), digit.clone().one_or_more()]);
    let exponent = Regex::sequence([
        Regex::bytes(b"eE"),
        Regex::bytes(b"+-").optional(),
        digit.one_or_more(),
    ]);
    Regex::sequence([
        Regex::byte(b'-').optional(),
        integer,
        fraction.optional(),
        exponent.optional(),
    ])
}

#[cfg(test)]
mod tests;
