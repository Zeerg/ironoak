//! Build immutable lexer and canonical LR(1) tables for the assembly runtime.
//!
//! Patterns match bytes, not Unicode characters. The host must validate UTF-8.
//! The lexer uses maximal munch. Declaration order resolves equal-length matches,
//! including skip tokens. EOF and ERROR have IDs 0 and 1. All user terminals
//! precede all nonterminals in the compiled tables.
//!
//! # Extension example
//!
//! ```
//! use ironoak_grammar::{GrammarBuilder, Regex};
//! use std::sync::OnceLock;
//!
//! fn grammar() -> &'static ironoak_abi::Grammar {
//!     static TABLES: OnceLock<ironoak_grammar::OwnedGrammar> = OnceLock::new();
//!     TABLES.get_or_init(|| {
//!         let mut builder = GrammarBuilder::new();
//!         let word = builder.terminal("word", Regex::range(b'a', b'z').one_or_more(), true);
//!         builder.skip("space", Regex::byte(b' ').one_or_more());
//!         let document = builder.nonterminal("document", true);
//!         builder.production(document, [word]);
//!         builder.start(document);
//!         builder.compile().expect("valid extension grammar")
//!     }).as_abi()
//! }
//!
//! #[unsafe(no_mangle)]
//! pub extern "C" fn ironoak_grammar_v1() -> *const ironoak_abi::Grammar {
//!     grammar()
//! }
//! ```
//!
//! Export a C function that returns `grammar()` as a pointer to publish an
//! extension. Keep its owner alive while the host uses the tables. No runtime
//! lexer or parser callbacks are needed. Unannotated conflicts are errors.

mod builder;
mod codec;
mod fast_tables;
mod lexer;
mod owned;
mod parser;
mod regex;
mod types;

pub use builder::GrammarBuilder;
pub use fast_tables::{FastTablesAbi, OwnedFastTables};
pub use ironoak_abi::ModeAction;
pub use owned::OwnedGrammar;
pub use regex::Regex;
pub use types::{CompileError, LexerMode, Limits, ProductionId, Symbol};

#[cfg(test)]
mod tests;
