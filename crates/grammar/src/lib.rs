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

mod fast_tables;

pub use fast_tables::{FastTablesAbi, OwnedFastTables};

use std::collections::BTreeSet;
use std::fmt;

use ironoak_abi::{
    AmbiguityGrammar, ContextGrammar, Grammar, ModeGrammar, PrefixAlternative, PrefixGrammar,
    Production, ReductionAction, SymbolName,
};

mod lexer;
mod parser;
mod regex;

pub use ironoak_abi::ModeAction;
pub use regex::Regex;

/// A declaration handle, not a compiled ABI symbol ID.
/// Use handles only with the builder that created them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Symbol(usize);

/// A production handle used only to annotate an explicit parser ambiguity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProductionId(usize);

/// A lexer mode declaration handle. Mode zero is always [`LexerMode::DEFAULT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LexerMode(usize);

impl LexerMode {
    pub const DEFAULT: Self = Self(0);

    pub const fn id(self) -> u32 {
        self.0 as u32
    }
}

impl Symbol {
    /// EOF is implicit. Do not include it in a production.
    pub const EOF: Self = Self(0);
    /// ERROR represents an unrecognized input byte and can appear in productions.
    /// The runtime does not insert synthetic ERROR tokens for syntax errors.
    pub const ERROR: Self = Self(1);
}

/// Bounds compiler memory and table growth. Limits also apply to intermediate states.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_symbols: usize,
    pub max_productions: usize,
    pub max_nfa_states: usize,
    pub max_dfa_states: usize,
    pub max_lr_states: usize,
    /// Maximum total LR items across all stored states.
    pub max_lr_items: usize,
    /// Maximum entries in the lexer table or the combined parser tables.
    pub max_table_entries: usize,
    pub max_regex_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_symbols: 4_096,
            max_productions: 16_384,
            max_nfa_states: 16_384,
            max_dfa_states: 4_096,
            max_lr_states: 8_192,
            max_lr_items: 1_000_000,
            max_table_entries: 16_777_216,
            max_regex_depth: 128,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompileError {
    InvalidGrammar(String),
    InvalidRegex {
        token: String,
        reason: String,
    },
    NullableToken {
        token: String,
    },
    Conflict {
        state: u32,
        lookahead: String,
        existing: i32,
        incoming: i32,
    },
    LimitExceeded {
        resource: &'static str,
        limit: usize,
    },
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGrammar(reason) => write!(f, "invalid grammar: {reason}"),
            Self::InvalidRegex { token, reason } => {
                write!(f, "invalid pattern for token {token:?}: {reason}")
            }
            Self::NullableToken { token } => write!(f, "token {token:?} can match an empty input"),
            Self::Conflict {
                state,
                lookahead,
                existing,
                incoming,
            } => write!(
                f,
                "LR(1) conflict in state {state} on {lookahead:?}: {} versus {}",
                action_name(*existing),
                action_name(*incoming)
            ),
            Self::LimitExceeded { resource, limit } => {
                write!(f, "compiler limit exceeded: {resource} (limit {limit})")
            }
        }
    }
}

impl std::error::Error for CompileError {}

fn action_name(action: i32) -> String {
    match action {
        ironoak_abi::ACCEPT => "accept".into(),
        1.. => format!("shift to state {}", action - 1),
        0 => "error".into(),
        _ => format!("reduce production {}", -(i64::from(action)) - 1),
    }
}

struct Declaration {
    name: String,
    flags: u32,
    kind: Kind,
}

enum Kind {
    Reserved,
    Terminal(Regex),
    Nonterminal,
}

struct Rule {
    lhs: Symbol,
    rhs: Vec<Symbol>,
}

struct ModeDeclaration {
    name: String,
    active: BTreeSet<usize>,
}

/// Declares symbols and productions. Compilation consumes the builder.
pub struct GrammarBuilder {
    declarations: Vec<Declaration>,
    rules: Vec<Rule>,
    ambiguity_annotations: Vec<(ProductionId, ProductionId, Symbol)>,
    shift_commitments: Vec<(ProductionId, ProductionId, Symbol)>,
    prefix_alternatives: Vec<(Symbol, Symbol, u32)>,
    start: Option<Symbol>,
    limits: Limits,
    merge_compatible_states: bool,
    modes: Vec<ModeDeclaration>,
    mode_actions: Vec<(LexerMode, Symbol, ModeAction)>,
    delimiter_captures: Vec<(LexerMode, Symbol, LexerMode, Symbol, u32)>,
    invalid_mode_config: bool,
    mode_configured: bool,
    name_classifiers: Vec<Symbol>,
    name_bindings: Vec<(Symbol, usize, Symbol)>,
    scope_pops: Vec<(Symbol, u16)>,
    scope_shifts: Vec<(Symbol, Symbol, u16, u16)>,
}

impl Default for GrammarBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl GrammarBuilder {
    pub fn new() -> Self {
        Self {
            declarations: vec![
                Declaration {
                    name: "EOF".into(),
                    flags: 0,
                    kind: Kind::Reserved,
                },
                Declaration {
                    name: "ERROR".into(),
                    flags: ironoak_abi::SYMBOL_NAMED,
                    kind: Kind::Reserved,
                },
            ],
            rules: Vec::new(),
            ambiguity_annotations: Vec::new(),
            shift_commitments: Vec::new(),
            prefix_alternatives: Vec::new(),
            start: None,
            limits: Limits::default(),
            merge_compatible_states: false,
            modes: vec![ModeDeclaration {
                name: "DEFAULT".into(),
                active: BTreeSet::new(),
            }],
            mode_actions: Vec::new(),
            delimiter_captures: Vec::new(),
            invalid_mode_config: false,
            mode_configured: false,
            name_classifiers: Vec::new(),
            name_bindings: Vec::new(),
            scope_pops: Vec::new(),
            scope_shifts: Vec::new(),
        }
    }

    pub fn limits(&mut self, limits: Limits) -> &mut Self {
        self.limits = limits;
        self
    }

    /// Merges compatible LR(0) cores. Canonical LR(1) is the default.
    pub fn merge_compatible_states(&mut self, enabled: bool) -> &mut Self {
        self.merge_compatible_states = enabled;
        self
    }

    /// Earlier terminals win equal-length lexer matches.
    pub fn terminal(&mut self, name: impl Into<String>, pattern: Regex, named: bool) -> Symbol {
        self.declare(
            name.into(),
            if named { ironoak_abi::SYMBOL_NAMED } else { 0 },
            Kind::Terminal(pattern),
        )
    }

    /// Skip terminals have IDs but cannot appear in productions.
    pub fn skip(&mut self, name: impl Into<String>, pattern: Regex) -> Symbol {
        self.declare(
            name.into(),
            ironoak_abi::SYMBOL_SKIP,
            Kind::Terminal(pattern),
        )
    }

    pub fn nonterminal(&mut self, name: impl Into<String>, named: bool) -> Symbol {
        self.declare(
            name.into(),
            if named { ironoak_abi::SYMBOL_NAMED } else { 0 },
            Kind::Nonterminal,
        )
    }

    fn declare(&mut self, name: String, flags: u32, kind: Kind) -> Symbol {
        let symbol = Symbol(self.declarations.len());
        if matches!(&kind, Kind::Terminal(_)) {
            self.modes[0].active.insert(symbol.0);
        }
        self.declarations.push(Declaration { name, flags, kind });
        symbol
    }

    /// Declares a mode. The default mode has handle zero and is always present.
    pub fn lexer_mode(&mut self, name: impl Into<String>) -> LexerMode {
        let mode = LexerMode(self.modes.len());
        self.modes.push(ModeDeclaration {
            name: name.into(),
            active: BTreeSet::new(),
        });
        mode
    }

    /// Sets the modes in which this terminal is active.
    pub fn set_token_modes(&mut self, symbol: Symbol, modes: &[LexerMode]) -> &mut Self {
        self.mode_configured = true;
        if symbol.0 >= self.declarations.len()
            || modes.iter().any(|mode| mode.0 >= self.modes.len())
        {
            self.invalid_mode_config = true;
        }
        for mode in &mut self.modes {
            mode.active.remove(&symbol.0);
        }
        for &mode in modes {
            if let Some(declaration) = self.modes.get_mut(mode.0) {
                declaration.active.insert(symbol.0);
            }
        }
        self
    }

    /// Copies the current active terminal set from one mode to another.
    pub fn copy_lexer_mode(&mut self, from: LexerMode, to: LexerMode) -> &mut Self {
        self.mode_configured = true;
        if from.0 < self.modes.len() && to.0 < self.modes.len() {
            let active = self.modes[from.0].active.clone();
            self.modes[to.0].active = active;
        } else {
            self.invalid_mode_config = true;
        }
        self
    }

    /// Sets the action applied after this token is accepted in the given mode.
    pub fn mode_action(
        &mut self,
        mode: LexerMode,
        symbol: Symbol,
        action: ModeAction,
    ) -> &mut Self {
        self.mode_configured = true;
        self.mode_actions.push((mode, symbol, action));
        self
    }

    /// Captures this token's source span for use as a dynamic closing delimiter.
    /// Flags use the ABI `CAPTURE_*` constants.
    pub fn capture_delimiter(
        &mut self,
        mode: LexerMode,
        token: Symbol,
        body_mode: LexerMode,
        end_token: Symbol,
        flags: u32,
    ) -> &mut Self {
        self.mode_configured = true;
        self.delimiter_captures
            .push((mode, token, body_mode, end_token, flags));
        self
    }

    /// An empty RHS declares an epsilon production.
    pub fn production(&mut self, lhs: Symbol, rhs: impl IntoIterator<Item = Symbol>) -> &mut Self {
        self.rules.push(Rule {
            lhs,
            rhs: rhs.into_iter().collect(),
        });
        self
    }

    /// Adds a production and returns its stable handle for ambiguity annotations.
    pub fn production_id(
        &mut self,
        lhs: Symbol,
        rhs: impl IntoIterator<Item = Symbol>,
    ) -> ProductionId {
        let id = ProductionId(self.rules.len());
        self.rules.push(Rule {
            lhs,
            rhs: rhs.into_iter().collect(),
        });
        id
    }

    /// Allows a conflict between two productions on one lookahead terminal.
    /// All other conflicts remain compile errors.
    pub fn allow_conflict(
        &mut self,
        first: ProductionId,
        second: ProductionId,
        lookahead: Symbol,
    ) -> &mut Self {
        self.ambiguity_annotations.push((first, second, lookahead));
        self
    }

    /// Commits a shift instead of retrying the specified reduction.
    /// Every production that directly owns the shift must opt in.
    pub fn commit_shift(
        &mut self,
        reduction: ProductionId,
        shift: ProductionId,
        lookahead: Symbol,
    ) -> &mut Self {
        self.shift_commitments.push((reduction, shift, lookahead));
        self
    }

    /// Allows a shorter terminal when the parser has no action for the raw terminal.
    /// Both terminals must have no lexer, layout, or name-classification effects.
    pub fn prefix_alternative(
        &mut self,
        raw: Symbol,
        replacement: Symbol,
        prefix_bytes: u32,
    ) -> &mut Self {
        self.prefix_alternatives
            .push((raw, replacement, prefix_bytes));
        self
    }

    /// Marks a raw identifier token for runtime name classification.
    pub fn classify_names(&mut self, raw: Symbol) -> &mut Self {
        self.name_classifiers.push(raw);
        self
    }

    /// Binds a child node of every production with `lhs` to `target`.
    pub fn bind_name(&mut self, lhs: Symbol, child_index: usize, target: Symbol) -> &mut Self {
        self.name_bindings.push((lhs, child_index, target));
        self
    }

    /// Pops `count` scopes after each reduction of `lhs`.
    pub fn pop_scope_on_reduce(&mut self, lhs: Symbol, count: u16) -> &mut Self {
        self.scope_pops.push((lhs, count));
        self
    }

    /// Applies a packed scope event to direct shifts in productions of `lhs`.
    pub fn scope_on_shift(
        &mut self,
        lhs: Symbol,
        terminal: Symbol,
        pop: u16,
        push: u16,
    ) -> &mut Self {
        self.scope_shifts.push((lhs, terminal, pop, push));
        self
    }

    pub fn start(&mut self, start: Symbol) -> &mut Self {
        self.start = Some(start);
        self
    }

    /// Set ABI flags for a declared symbol. Compilation validates their use.
    pub fn set_symbol_flags(&mut self, symbol: Symbol, flags: u32) -> &mut Self {
        if let Some(decl) = self.declarations.get_mut(symbol.0) {
            decl.flags = flags;
        } else {
            self.invalid_mode_config = true;
        }
        self
    }

    pub fn compile(self) -> Result<OwnedGrammar, CompileError> {
        let invalid = |message: String| CompileError::InvalidGrammar(message);
        if self.invalid_mode_config {
            return Err(invalid("mode configuration uses an invalid handle".into()));
        }
        if self.modes.len() == 1 && self.mode_configured {
            return Err(invalid(
                "lexer mode configuration requires a declared non-default mode".into(),
            ));
        }
        check_limit(
            self.declarations.len(),
            self.limits.max_symbols.min(u32::MAX as usize - 1),
            "symbols",
        )?;
        check_limit(
            self.rules.len(),
            self.limits.max_productions.min(i32::MAX as usize - 1),
            "productions",
        )?;
        if self.modes.len() > ironoak_abi::MAX_LEXER_MODES as usize {
            return Err(invalid("too many lexer modes".into()));
        }
        let mode_names: BTreeSet<_> = self.modes.iter().map(|mode| &mode.name).collect();
        if mode_names.len() != self.modes.len()
            || self.modes.iter().any(|mode| mode.name.is_empty())
        {
            return Err(invalid("empty or duplicate lexer mode name".into()));
        }
        if self.modes.iter().any(|mode| {
            mode.active.iter().any(|&index| {
                !self
                    .declarations
                    .get(index)
                    .is_some_and(|d| matches!(&d.kind, Kind::Terminal(_)))
            })
        }) {
            return Err(invalid(
                "lexer mode contains an undeclared or nonterminal symbol".into(),
            ));
        }
        let mut names_seen = BTreeSet::new();
        for declaration in &self.declarations {
            if declaration.name.is_empty() || !names_seen.insert(&declaration.name) {
                return Err(invalid(format!(
                    "empty or duplicate symbol name {:?}",
                    declaration.name
                )));
            }
        }
        let mut layout = [0; 3];
        for (index, declaration) in self.declarations.iter().enumerate() {
            let flags = declaration.flags;
            let special = flags & !(ironoak_abi::SYMBOL_NAMED | ironoak_abi::SYMBOL_SKIP);
            let is_non_terminal_or_reserved =
                index < 2 || !matches!(declaration.kind, Kind::Terminal(_));
            if flags & !ironoak_abi::SYMBOL_FLAGS != 0
                || ((special != 0 || flags & ironoak_abi::SYMBOL_SKIP != 0)
                    && is_non_terminal_or_reserved)
                || (special != 0 && flags & ironoak_abi::SYMBOL_SKIP != 0)
                || special.count_ones() > 1
            {
                return Err(invalid(format!(
                    "invalid flags for symbol {:?}",
                    declaration.name
                )));
            }
            for (slot, flag) in layout.iter_mut().zip([
                ironoak_abi::SYMBOL_NEWLINE,
                ironoak_abi::SYMBOL_INDENT,
                ironoak_abi::SYMBOL_DEDENT,
            ]) {
                *slot += usize::from(flags & flag != 0);
            }
        }
        if layout != [0, 0, 0] && layout != [1, 1, 1] {
            return Err(invalid(
                "layout requires exactly one NEWLINE, INDENT, and DEDENT token".into(),
            ));
        }
        let is_nonterminal = |symbol: Symbol| {
            self.declarations
                .get(symbol.0)
                .is_some_and(|d| matches!(&d.kind, Kind::Nonterminal))
        };
        let start = self
            .start
            .ok_or_else(|| invalid("no start symbol was registered".into()))?;
        if !is_nonterminal(start) {
            return Err(invalid(
                "the start symbol must be a declared nonterminal".into(),
            ));
        }
        let mut has_rule = vec![false; self.declarations.len()];
        for (index, rule) in self.rules.iter().enumerate() {
            if !is_nonterminal(rule.lhs) {
                return Err(invalid(format!(
                    "production {index} has an undeclared or terminal LHS"
                )));
            }
            has_rule[rule.lhs.0] = true;
            for &symbol in &rule.rhs {
                let declaration = self.declarations.get(symbol.0).ok_or_else(|| {
                    invalid(format!("production {index} uses an undeclared symbol"))
                })?;
                if symbol == Symbol::EOF || declaration.flags & ironoak_abi::SYMBOL_SKIP != 0 {
                    return Err(invalid(format!(
                        "production {index} uses EOF or skip token {:?}",
                        declaration.name
                    )));
                }
            }
        }
        for (index, declaration) in self.declarations.iter().enumerate() {
            if matches!(&declaration.kind, Kind::Nonterminal) && !has_rule[index] {
                return Err(invalid(format!(
                    "nonterminal {:?} has no productions",
                    declaration.name
                )));
            }
        }

        let mut order: Vec<usize> = (0..self.declarations.len())
            .filter(|&i| !matches!(&self.declarations[i].kind, Kind::Nonterminal))
            .collect();
        let terminal_count = order.len();
        order.extend(
            (0..self.declarations.len())
                .filter(|&i| matches!(&self.declarations[i].kind, Kind::Nonterminal)),
        );
        let mut symbol_ids = vec![0u32; order.len()];
        for (id, &index) in order.iter().enumerate() {
            symbol_ids[index] = id as u32;
        }
        let tokens: Vec<_> = order[..terminal_count]
            .iter()
            .filter_map(|&index| {
                let declaration = &self.declarations[index];
                match &declaration.kind {
                    Kind::Terminal(pattern) => {
                        Some((symbol_ids[index], declaration.name.as_str(), pattern))
                    }
                    _ => None,
                }
            })
            .collect();
        let mut mode_actions = self.mode_actions.clone();
        for &(mode, token, body_mode, end_token, flags) in &self.delimiter_captures {
            let Some(token_decl) = self.declarations.get(token.0) else {
                return Err(invalid("delimiter capture uses an undeclared token".into()));
            };
            let Some(end_decl) = self.declarations.get(end_token.0) else {
                return Err(invalid("delimiter close uses an undeclared token".into()));
            };
            if mode.0 >= self.modes.len()
                || body_mode.0 >= self.modes.len()
                || token.0 < 2
                || !matches!(&token_decl.kind, Kind::Terminal(_))
                || end_token.0 < 2
                || !matches!(&end_decl.kind, Kind::Terminal(_))
                || end_decl.flags & ironoak_abi::SYMBOL_SKIP != 0
                || symbol_ids[end_token.0] > u16::MAX as u32
                || flags
                    & !(ironoak_abi::CAPTURE_TRIM_PAIR
                        | ironoak_abi::CAPTURE_STRIP_TABS
                        | ironoak_abi::CAPTURE_IDENTIFIER_BOUNDARY
                        | ironoak_abi::CAPTURE_VALIDATE_INDENT
                        | ironoak_abi::CAPTURE_STRIP_WHITESPACE)
                    != 0
            {
                return Err(invalid("invalid delimiter capture configuration".into()));
            }
            mode_actions.push((
                mode,
                token,
                ModeAction {
                    operation: ironoak_abi::MODE_CAPTURE,
                    target: body_mode.0 as u32 | (symbol_ids[end_token.0] << 8) | flags,
                },
            ));
        }
        for &(mode, symbol, action) in &mode_actions {
            let Some(declaration) = self.declarations.get(symbol.0) else {
                return Err(invalid("mode action uses an undeclared token".into()));
            };
            let Kind::Terminal(pattern) = &declaration.kind else {
                return Err(invalid("mode action requires a terminal".into()));
            };
            let operation = action.operation & ironoak_abi::MODE_OPERATION_MASK;
            let prefix = (action.operation >> ironoak_abi::MODE_PREFIX_SHIFT) as usize;
            let min_len = pattern.minimum_len(self.limits.max_regex_depth)?;
            if mode.0 >= self.modes.len()
                || symbol.0 < 2
                || prefix > min_len.unwrap_or(usize::MAX)
                || operation > ironoak_abi::MODE_BEGIN
                || (matches!(operation, ironoak_abi::MODE_PUSH | ironoak_abi::MODE_SWITCH)
                    && action.target >= self.modes.len() as u32)
                || (operation == ironoak_abi::MODE_ENTER
                    && ((action.target & 0xffff) >= self.modes.len() as u32
                        || (action.target >> 16) >= self.modes.len() as u32))
                || (operation == ironoak_abi::MODE_BEGIN && action.target > self.modes.len() as u32)
                || (operation == ironoak_abi::MODE_CAPTURE
                    && ((action.target & 0xe000_0000) != 0
                        || (action.target & 0xff) >= self.modes.len() as u32
                        || ((action.target >> 8) & 0xffff) < 2
                        || ((action.target >> 8) & 0xffff) as usize >= terminal_count
                        || self.declarations[order[((action.target >> 8) & 0xffff) as usize]]
                            .flags
                            & ironoak_abi::SYMBOL_SKIP
                            != 0))
                || (!matches!(
                    operation,
                    ironoak_abi::MODE_PUSH
                        | ironoak_abi::MODE_SWITCH
                        | ironoak_abi::MODE_ENTER
                        | ironoak_abi::MODE_CAPTURE
                        | ironoak_abi::MODE_BEGIN
                ) && action.target != 0)
            {
                return Err(invalid("invalid lexer mode action".into()));
            }
        }
        let (lexer, mode_starts) = if self.modes.len() == 1 {
            (lexer::compile(&tokens, &self.limits)?, Vec::new())
        } else {
            compile_mode_lexers(
                &self.modes,
                &order,
                &self.declarations,
                &symbol_ids,
                &self.limits,
            )?
        };
        let mode_actions = if self.modes.len() == 1 {
            None
        } else {
            let entries = check_table(self.modes.len(), terminal_count, &self.limits)?;
            let mut actions = vec![ModeAction::default(); entries];
            for &(mode, symbol, action) in &mode_actions {
                actions[mode.0 * terminal_count + symbol_ids[symbol.0] as usize] = action;
            }
            Some(actions.into_boxed_slice())
        };
        let rules: Vec<_> = self
            .rules
            .iter()
            .map(|rule| parser::Rule {
                lhs: symbol_ids[rule.lhs.0],
                rhs: rule.rhs.iter().map(|s| symbol_ids[s.0]).collect(),
            })
            .collect();
        let prefix_enabled = !self.prefix_alternatives.is_empty();
        let context_enabled = prefix_enabled
            || !self.name_classifiers.is_empty()
            || !self.name_bindings.is_empty()
            || !self.scope_pops.is_empty()
            || !self.scope_shifts.is_empty()
            || !self.ambiguity_annotations.is_empty();
        let mut classifiers = Vec::new();
        for raw in &self.name_classifiers {
            let Some(decl) = self.declarations.get(raw.0) else {
                return Err(invalid("name classifier uses an undeclared token".into()));
            };
            if raw.0 < 2
                || !matches!(&decl.kind, Kind::Terminal(_))
                || decl.flags & ironoak_abi::SYMBOL_SKIP != 0
            {
                return Err(invalid(
                    "name classifier must be a non-skip terminal".into(),
                ));
            }
            classifiers.push(symbol_ids[raw.0]);
        }
        classifiers.sort_unstable();
        classifiers.dedup();
        let mut ambiguity_annotations = Vec::with_capacity(self.ambiguity_annotations.len());
        let mut ambiguity_seen = BTreeSet::new();
        for &(first, second, lookahead) in &self.ambiguity_annotations {
            let Some(first_rule) = self.rules.get(first.0) else {
                return Err(invalid(
                    "ambiguity annotation uses an unknown production".into(),
                ));
            };
            let Some(second_rule) = self.rules.get(second.0) else {
                return Err(invalid(
                    "ambiguity annotation uses an unknown production".into(),
                ));
            };
            let Some(token) = self.declarations.get(lookahead.0) else {
                return Err(invalid("ambiguity lookahead is undeclared".into()));
            };
            if first == second
                || (lookahead != Symbol::EOF
                    && (!matches!(&token.kind, Kind::Terminal(_))
                        || token.flags & ironoak_abi::SYMBOL_SKIP != 0))
                || !ambiguity_seen.insert((first.0, second.0, lookahead.0))
            {
                return Err(invalid("invalid or duplicate ambiguity annotation".into()));
            }
            let _ = (first_rule, second_rule);
            ambiguity_annotations.push((first.0, second.0, symbol_ids[lookahead.0]));
        }
        let mut shift_commitments = Vec::with_capacity(self.shift_commitments.len());
        let mut commitment_seen = BTreeSet::new();
        for &(reduction, shift, lookahead) in &self.shift_commitments {
            let Some(shift_rule) = self.rules.get(shift.0) else {
                return Err(invalid(
                    "shift commitment uses an unknown production".into(),
                ));
            };
            let Some(token) = self.declarations.get(lookahead.0) else {
                return Err(invalid("shift commitment lookahead is undeclared".into()));
            };
            if self.rules.get(reduction.0).is_none()
                || !matches!(&token.kind, Kind::Terminal(_))
                || token.flags & ironoak_abi::SYMBOL_SKIP != 0
                || !shift_rule.rhs.contains(&lookahead)
                || !commitment_seen.insert((reduction.0, shift.0, lookahead.0))
            {
                return Err(invalid("invalid or duplicate shift commitment".into()));
            }
            shift_commitments.push((reduction.0, shift.0, symbol_ids[lookahead.0]));
        }
        let mut reductions = vec![ReductionAction::default(); rules.len()];
        let mut bound_lhs = BTreeSet::new();
        for &(lhs, child_index, target) in &self.name_bindings {
            if !is_nonterminal(lhs) || !bound_lhs.insert(lhs.0) {
                return Err(invalid("invalid or duplicate name binding LHS".into()));
            }
            let Some(decl) = self.declarations.get(target.0) else {
                return Err(invalid("name binding target is undeclared".into()));
            };
            if target.0 < 2
                || !matches!(&decl.kind, Kind::Terminal(_))
                || decl.flags & ironoak_abi::SYMBOL_SKIP != 0
            {
                return Err(invalid(
                    "name binding target must be a non-skip terminal".into(),
                ));
            }
            let mut found = false;
            for (index, rule) in self.rules.iter().enumerate().filter(|(_, r)| r.lhs == lhs) {
                found = true;
                if child_index >= rule.rhs.len() {
                    return Err(invalid(format!(
                        "name binding child index is out of range for production {index}"
                    )));
                }
                reductions[index] = ReductionAction {
                    operation: ironoak_abi::REDUCE_BIND,
                    child_index: child_index as u32,
                    symbol: symbol_ids[target.0],
                    count: 0,
                };
            }
            if !found {
                return Err(invalid("name binding LHS has no production".into()));
            }
        }
        let mut popped_lhs = BTreeSet::new();
        for &(lhs, count) in &self.scope_pops {
            if !is_nonterminal(lhs) || count == 0 || !popped_lhs.insert(lhs.0) {
                return Err(invalid("invalid or duplicate scope pop annotation".into()));
            }
            let mut found = false;
            for (index, _) in self.rules.iter().enumerate().filter(|(_, r)| r.lhs == lhs) {
                found = true;
                if reductions[index].operation != ironoak_abi::REDUCE_NONE {
                    return Err(invalid(
                        "production has incompatible reduction annotations".into(),
                    ));
                }
                reductions[index] = ReductionAction {
                    operation: ironoak_abi::REDUCE_POP,
                    child_index: 0,
                    symbol: 0,
                    count: count as u32,
                };
            }
            if !found {
                return Err(invalid("scope pop LHS has no production".into()));
            }
        }
        check_limit(classifiers.len(), u32::MAX as usize, "name classifiers")?;
        let mut scope_events = Vec::new();
        let mut seen_scope = BTreeSet::new();
        for &(lhs, terminal, pop, push) in &self.scope_shifts {
            let Some(decl) = self.declarations.get(terminal.0) else {
                return Err(invalid("scope shift terminal is undeclared".into()));
            };
            if !is_nonterminal(lhs)
                || !matches!(&decl.kind, Kind::Terminal(_))
                || decl.flags & ironoak_abi::SYMBOL_SKIP != 0
                || !seen_scope.insert((lhs.0, terminal.0))
                || !self
                    .rules
                    .iter()
                    .any(|r| r.lhs == lhs && r.rhs.contains(&terminal))
            {
                return Err(invalid(
                    "invalid or duplicate scope shift annotation".into(),
                ));
            }
            scope_events.push((symbol_ids[lhs.0], symbol_ids[terminal.0], pop, push));
        }
        let names: Vec<_> = order
            .iter()
            .map(|&i| self.declarations[i].name.as_str())
            .collect();
        let mut name_terminals = classifiers.clone();
        name_terminals.extend(reductions.iter().filter_map(|action| {
            (action.operation == ironoak_abi::REDUCE_BIND).then_some(action.symbol)
        }));
        name_terminals.sort_unstable();
        name_terminals.dedup();
        let symbol_flags: Box<[_]> = order.iter().map(|&i| self.declarations[i].flags).collect();
        let prefix_alternatives = if prefix_enabled {
            let mut alternatives = vec![PrefixAlternative::default(); terminal_count];
            let mut seen = BTreeSet::new();
            for &(raw, replacement, prefix_bytes) in &self.prefix_alternatives {
                let Some(Declaration {
                    kind: Kind::Terminal(pattern),
                    ..
                }) = self.declarations.get(raw.0)
                else {
                    return Err(invalid("prefix raw symbol must be a terminal".into()));
                };
                let min_len = pattern.minimum_len(self.limits.max_regex_depth)?;
                if !self
                    .declarations
                    .get(replacement.0)
                    .is_some_and(|decl| matches!(&decl.kind, Kind::Terminal(_)))
                    || !seen.insert(raw)
                    || prefix_bytes == 0
                    || min_len.is_none_or(|minimum| prefix_bytes as usize >= minimum)
                {
                    return Err(invalid("invalid or duplicate prefix alternative".into()));
                }
                alternatives[symbol_ids[raw.0] as usize] = PrefixAlternative {
                    symbol: symbol_ids[replacement.0],
                    prefix_bytes,
                };
            }
            validate_prefix_alternatives(
                &alternatives,
                &symbol_flags,
                &classifiers,
                &reductions,
                mode_actions.as_deref(),
            )?;
            Some(alternatives.into_boxed_slice())
        } else {
            None
        };
        let parser = parser::compile(
            &rules,
            symbol_ids[start.0],
            terminal_count,
            &names,
            parser::NameMetadata {
                scope_events: &scope_events,
                name_terminals: &name_terminals,
            },
            &ambiguity_annotations,
            &shift_commitments,
            self.merge_compatible_states,
            &self.limits,
        )?;
        if !ambiguity_annotations.is_empty() && !parser.had_conflicts {
            return Err(invalid(
                "ambiguity annotations did not authorize a conflict".into(),
            ));
        }

        let lex_transitions = lexer.transitions.into_boxed_slice();
        let lex_accepts = lexer.accepts.into_boxed_slice();
        let parse_actions = parser.actions.into_boxed_slice();
        let parse_gotos = parser.gotos.into_boxed_slice();
        let mut scope_actions = parser.scope_actions;
        if context_enabled && scope_actions.is_empty() {
            scope_actions.resize(
                check_table(parser.state_count as usize, terminal_count, &self.limits)?,
                0,
            );
        }
        let scope_actions = scope_actions.into_boxed_slice();
        let conflict_lookup = parser.conflict_lookup.into_boxed_slice();
        let conflicts = parser.conflicts.into_boxed_slice();
        let choices = parser.choices.into_boxed_slice();
        let classifiers = classifiers.into_boxed_slice();
        let reductions = reductions.into_boxed_slice();
        let productions: Box<[_]> = rules
            .iter()
            .map(|r| Production {
                lhs: r.lhs,
                rhs_len: r.rhs.len() as u32,
            })
            .collect();
        let name_storage: Box<[Box<str>]> =
            names.iter().map(|name| Box::<str>::from(*name)).collect();
        let symbol_names: Box<[_]> = name_storage
            .iter()
            .map(|name| SymbolName {
                data: name.as_ptr(),
                len: name.len(),
            })
            .collect();
        let abi = Box::new(Grammar {
            abi_version: if prefix_enabled {
                ironoak_abi::PREFIX_ABI_VERSION
            } else if !conflicts.is_empty() {
                ironoak_abi::AMBIGUITY_ABI_VERSION
            } else if context_enabled {
                ironoak_abi::CONTEXT_ABI_VERSION
            } else if self.modes.len() == 1 {
                ironoak_abi::ABI_VERSION
            } else {
                ironoak_abi::MODE_ABI_VERSION
            },
            symbol_count: order.len() as u32,
            terminal_count: terminal_count as u32,
            nonterminal_count: (order.len() - terminal_count) as u32,
            state_count: parser.state_count,
            production_count: productions.len() as u32,
            lexer_state_count: lex_accepts.len() as u32,
            start_symbol: symbol_ids[start.0],
            lex_transitions: lex_transitions.as_ptr(),
            lex_accepts: lex_accepts.as_ptr(),
            parse_actions: parse_actions.as_ptr(),
            parse_gotos: parse_gotos.as_ptr(),
            productions: productions.as_ptr(),
            symbol_flags: symbol_flags.as_ptr(),
            symbol_names: symbol_names.as_ptr(),
        });
        let mode_starts = (!mode_starts.is_empty()).then(|| mode_starts.into_boxed_slice());
        let mode_abi = mode_starts
            .as_ref()
            .zip(mode_actions.as_ref())
            .map(|(starts, actions)| {
                Box::new(ModeGrammar {
                    common: copy_grammar(&abi),
                    mode_count: self.modes.len() as u32,
                    reserved: 0,
                    mode_start_states: starts.as_ptr(),
                    mode_actions: actions.as_ptr(),
                })
            });
        let context_abi = context_enabled.then(|| {
            let modes = ModeGrammar {
                common: copy_grammar(&abi),
                mode_count: mode_abi.as_ref().map_or(0, |mode| mode.mode_count),
                reserved: 0,
                mode_start_states: mode_abi
                    .as_ref()
                    .map_or(std::ptr::null(), |mode| mode.mode_start_states),
                mode_actions: mode_abi
                    .as_ref()
                    .map_or(std::ptr::null(), |mode| mode.mode_actions),
            };
            Box::new(ContextGrammar {
                modes,
                classifier_count: classifiers.len() as u32,
                reserved: 0,
                classifiers: classifiers.as_ptr(),
                reduction_actions: reductions.as_ptr(),
                scope_actions: scope_actions.as_ptr(),
            })
        });
        let ambiguity_abi = (prefix_enabled || !conflicts.is_empty()).then(|| {
            let context = context_abi
                .as_ref()
                .expect("ambiguity metadata enables context ABI");
            Box::new(AmbiguityGrammar {
                context: copy_context(context),
                conflict_count: conflicts.len() as u32,
                choice_count: choices.len() as u32,
                conflict_lookup: conflict_lookup.as_ptr(),
                conflicts: conflicts.as_ptr(),
                choices: choices.as_ptr(),
            })
        });
        let prefix_abi = prefix_alternatives.as_ref().map(|alternatives| {
            Box::new(PrefixGrammar {
                ambiguity: copy_ambiguity(ambiguity_abi.as_ref().expect("ABI5 ambiguity metadata")),
                prefix_alternatives: alternatives.as_ptr(),
            })
        });
        Ok(OwnedGrammar {
            abi,
            mode_abi,
            context_abi,
            ambiguity_abi,
            prefix_abi,
            _prefix_alternatives: prefix_alternatives,
            _classifiers: classifiers,
            _reduction_actions: reductions,
            _scope_actions: scope_actions,
            _conflict_lookup: conflict_lookup,
            _conflicts: conflicts,
            _choices: choices,
            _mode_starts: mode_starts,
            _mode_actions: mode_actions,
            symbol_ids: symbol_ids.into_boxed_slice(),
            _lex_transitions: lex_transitions,
            _lex_accepts: lex_accepts,
            _parse_actions: parse_actions,
            _parse_gotos: parse_gotos,
            _productions: productions,
            _symbol_flags: symbol_flags,
            _symbol_names: symbol_names,
            _name_storage: name_storage,
        })
    }
}

/// Owns all ABI storage. Moving this value does not move its tables or ABI header.
/// No mutable table access is available. Keep this owner alive during runtime use.
pub struct OwnedGrammar {
    abi: Box<Grammar>,
    mode_abi: Option<Box<ModeGrammar>>,
    context_abi: Option<Box<ContextGrammar>>,
    ambiguity_abi: Option<Box<AmbiguityGrammar>>,
    prefix_abi: Option<Box<PrefixGrammar>>,
    _prefix_alternatives: Option<Box<[PrefixAlternative]>>,
    _classifiers: Box<[u32]>,
    _reduction_actions: Box<[ReductionAction]>,
    _scope_actions: Box<[u32]>,
    _conflict_lookup: Box<[u32]>,
    _conflicts: Box<[ironoak_abi::ConflictCell]>,
    _choices: Box<[i32]>,
    _mode_starts: Option<Box<[u32]>>,
    _mode_actions: Option<Box<[ModeAction]>>,
    symbol_ids: Box<[u32]>,
    _lex_transitions: Box<[u32]>,
    _lex_accepts: Box<[u32]>,
    _parse_actions: Box<[i32]>,
    _parse_gotos: Box<[u32]>,
    _productions: Box<[Production]>,
    _symbol_flags: Box<[u32]>,
    _symbol_names: Box<[SymbolName]>,
    _name_storage: Box<[Box<str>]>,
}

// SAFETY: All raw pointers target immutable, owned heap allocations. Moving or
// sharing the owner cannot change these allocations. References cannot outlive it.
unsafe impl Send for OwnedGrammar {}
unsafe impl Sync for OwnedGrammar {}

impl OwnedGrammar {
    pub fn as_abi(&self) -> &Grammar {
        if let Some(prefix) = &self.prefix_abi {
            return &prefix.ambiguity.context.modes.common;
        }
        if let Some(ambiguity) = &self.ambiguity_abi {
            return &ambiguity.context.modes.common;
        }
        self.context_abi
            .as_ref()
            .map(|context| &context.modes.common)
            .or_else(|| self.mode_abi.as_ref().map(|mode| &mode.common))
            .unwrap_or(&self.abi)
    }

    pub fn as_context_abi(&self) -> Option<&ContextGrammar> {
        self.prefix_abi
            .as_ref()
            .map(|prefix| &prefix.ambiguity.context)
            .or_else(|| {
                self.ambiguity_abi
                    .as_ref()
                    .map(|ambiguity| &ambiguity.context)
            })
            .or(self.context_abi.as_deref())
    }

    pub fn as_ambiguity_abi(&self) -> Option<&AmbiguityGrammar> {
        self.prefix_abi
            .as_ref()
            .map(|prefix| &prefix.ambiguity)
            .or(self.ambiguity_abi.as_deref())
    }

    pub fn as_prefix_abi(&self) -> Option<&PrefixGrammar> {
        self.prefix_abi.as_deref()
    }

    pub fn as_mode_abi(&self) -> Option<&ModeGrammar> {
        if let Some(prefix) = &self.prefix_abi {
            return (prefix.ambiguity.context.modes.mode_count != 0)
                .then_some(&prefix.ambiguity.context.modes);
        }
        if let Some(ambiguity) = &self.ambiguity_abi {
            return (ambiguity.context.modes.mode_count != 0).then_some(&ambiguity.context.modes);
        }
        if let Some(context) = &self.context_abi {
            return (context.modes.mode_count != 0).then_some(&context.modes);
        }
        self.mode_abi.as_deref()
    }

    /// Maps a declaration handle from this grammar to its final ABI ID.
    pub fn symbol_id(&self, symbol: Symbol) -> Option<u32> {
        self.symbol_ids.get(symbol.0).copied()
    }

    /// Returns the UTF-8 name of a compiled symbol ID.
    pub fn symbol_name(&self, symbol: u32) -> Option<&str> {
        self._name_storage.get(symbol as usize).map(|s| s.as_ref())
    }

    /// Returns all compiled symbol names indexed by symbol ID.
    pub fn symbol_names(&self) -> &[Box<str>] {
        &self._name_storage
    }

    /// Returns the symbol flag bitmask slice indexed by symbol ID.
    pub fn symbol_flags(&self) -> &[u32] {
        &self._symbol_flags
    }

    /// Returns the row-major lexer DFA transition table (`lexer_state_count * 256`).
    pub fn lex_transitions(&self) -> &[u32] {
        &self._lex_transitions
    }

    /// Returns the lexer DFA accepting terminal slice (`lexer_state_count`).
    pub fn lex_accepts(&self) -> &[u32] {
        &self._lex_accepts
    }

    /// Returns the row-major LR(1) action table (`state_count * terminal_count`).
    pub fn parse_actions(&self) -> &[i32] {
        &self._parse_actions
    }

    /// Returns the row-major LR(1) goto table (`state_count * nonterminal_count`).
    pub fn parse_gotos(&self) -> &[u32] {
        &self._parse_gotos
    }

    /// Returns the compiled production metadata slice (`production_count`).
    pub fn productions(&self) -> &[Production] {
        &self._productions
    }

    /// Returns ABI 3+ reduction actions, if enabled for this grammar.
    pub fn reduction_actions(&self) -> Option<&[ReductionAction]> {
        self.as_context_abi()
            .map(|_| self._reduction_actions.as_ref())
    }

    /// Returns ABI 3+ shift scope actions (`state_count * terminal_count`), if enabled.
    pub fn scope_actions(&self) -> Option<&[u32]> {
        self.as_context_abi().map(|_| self._scope_actions.as_ref())
    }

    /// Returns ABI 4+ dense conflict lookup (`state_count * terminal_count`), if enabled.
    pub fn conflict_lookup(&self) -> Option<&[u32]> {
        self.as_ambiguity_abi()
            .map(|_| self._conflict_lookup.as_ref())
    }

    /// Returns the number of ABI 4+ conflict cells in this grammar.
    pub fn conflict_count(&self) -> u32 {
        self.as_ambiguity_abi().map_or(0, |a| a.conflict_count)
    }

    /// Serializes compiled lexer, parser, symbol, and optional mode tables into a
    /// compact little-endian binary image (`IRONOAK1`) for zero-compilation loading.
    pub fn to_bytes(&self) -> Vec<u8> {
        let abi = self.as_abi();
        let mode_count = self.context_abi.as_ref().map_or_else(
            || self.mode_abi.as_ref().map_or(0, |m| m.mode_count),
            |context| context.modes.mode_count,
        );
        let mut out = Vec::new();
        out.extend_from_slice(b"IRONOAK1");
        for field in [
            abi.abi_version,
            abi.symbol_count,
            abi.terminal_count,
            abi.nonterminal_count,
            abi.state_count,
            abi.production_count,
            abi.lexer_state_count,
            abi.start_symbol,
            mode_count,
            self.symbol_ids.len() as u32,
        ] {
            out.extend_from_slice(&field.to_le_bytes());
        }
        for &id in &self.symbol_ids {
            out.extend_from_slice(&id.to_le_bytes());
        }
        for &t in &self._lex_transitions {
            out.extend_from_slice(&t.to_le_bytes());
        }
        for &a in &self._lex_accepts {
            out.extend_from_slice(&a.to_le_bytes());
        }
        for &a in &self._parse_actions {
            out.extend_from_slice(&a.to_le_bytes());
        }
        for &g in &self._parse_gotos {
            out.extend_from_slice(&g.to_le_bytes());
        }
        for p in &self._productions {
            out.extend_from_slice(&p.lhs.to_le_bytes());
            out.extend_from_slice(&p.rhs_len.to_le_bytes());
        }
        for &f in &self._symbol_flags {
            out.extend_from_slice(&f.to_le_bytes());
        }
        for name in &self._name_storage {
            out.extend_from_slice(&(name.len() as u32).to_le_bytes());
            out.extend_from_slice(name.as_bytes());
        }
        if let (Some(starts), Some(actions)) = (&self._mode_starts, &self._mode_actions) {
            for &s in starts {
                out.extend_from_slice(&s.to_le_bytes());
            }
            for a in actions {
                out.extend_from_slice(&a.operation.to_le_bytes());
                out.extend_from_slice(&a.target.to_le_bytes());
            }
        }
        if let Some(context) = &self.context_abi {
            out.extend_from_slice(&context.classifier_count.to_le_bytes());
            for &id in &self._classifiers {
                out.extend_from_slice(&id.to_le_bytes());
            }
            for action in &self._reduction_actions {
                for value in [
                    action.operation,
                    action.child_index,
                    action.symbol,
                    action.count,
                ] {
                    out.extend_from_slice(&value.to_le_bytes());
                }
            }
            for &action in &self._scope_actions {
                out.extend_from_slice(&action.to_le_bytes());
            }
        }
        if let Some(ambiguity) = &self.ambiguity_abi {
            out.extend_from_slice(&ambiguity.conflict_count.to_le_bytes());
            out.extend_from_slice(&ambiguity.choice_count.to_le_bytes());
            for &entry in &self._conflict_lookup {
                out.extend_from_slice(&entry.to_le_bytes());
            }
            for cell in &self._conflicts {
                for value in [
                    cell.state,
                    cell.terminal,
                    cell.first_choice,
                    cell.choice_count,
                ] {
                    out.extend_from_slice(&value.to_le_bytes());
                }
            }
            for &choice in &self._choices {
                out.extend_from_slice(&choice.to_le_bytes());
            }
        }
        if let Some(alternatives) = &self._prefix_alternatives {
            for alternative in alternatives {
                out.extend_from_slice(&alternative.symbol.to_le_bytes());
                out.extend_from_slice(&alternative.prefix_bytes.to_le_bytes());
            }
        }
        out
    }

    /// Serializes compiled tables into a compact word-RLE compressed binary image
    /// (`IRONOAK2`) that [`OwnedGrammar::from_bytes`] decodes transparently.
    pub fn to_compressed_bytes(&self) -> Vec<u8> {
        let raw = self.to_bytes();
        let word_count = raw.len() / 4;
        let tail = &raw[word_count * 4..];
        let mut out = Vec::with_capacity(raw.len() / 8 + 32);
        out.extend_from_slice(b"IRONOAK2");
        out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        let word_at = |idx: usize| -> u32 {
            let b = &raw[idx * 4..idx * 4 + 4];
            u32::from_le_bytes([b[0], b[1], b[2], b[3]])
        };
        let mut i = 0usize;
        while i < word_count {
            let val = word_at(i);
            let mut run = 1usize;
            while i + run < word_count && run < 0x7fff_ffff && word_at(i + run) == val {
                run += 1;
            }
            if run >= 3 {
                out.extend_from_slice(&(0x8000_0000u32 | (run as u32)).to_le_bytes());
                out.extend_from_slice(&val.to_le_bytes());
                i += run;
            } else {
                let lit_start = i;
                i += run;
                while i < word_count && (i - lit_start) < 0x7fff_ffff {
                    let v = word_at(i);
                    if i + 2 < word_count && word_at(i + 1) == v && word_at(i + 2) == v {
                        break;
                    }
                    i += 1;
                }
                let lit_len = (i - lit_start) as u32;
                out.extend_from_slice(&lit_len.to_le_bytes());
                out.extend_from_slice(&raw[lit_start * 4..i * 4]);
            }
        }
        out.extend_from_slice(tail);
        out
    }

    /// Deserializes a compiled grammar image produced by [`OwnedGrammar::to_bytes`]
    /// or [`OwnedGrammar::to_compressed_bytes`] without running NFA/DFA subset
    /// construction or canonical LR(1) closure.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CompileError> {
        let invalid = |msg: &str| CompileError::InvalidGrammar(msg.into());
        if bytes.len() >= 12 && &bytes[..8] == b"IRONOAK2" {
            const MAX_IR2_RAW_BYTES: usize = 128 * 1024 * 1024;
            let raw_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            if raw_len > MAX_IR2_RAW_BYTES {
                return Err(invalid("compressed grammar image exceeds size limit"));
            }
            let word_target = raw_len / 4;
            let tail_len = raw_len % 4;
            // Cap initial pre-allocation so a tiny crafted header cannot force a 128 MiB OOM.
            let initial_cap = raw_len.min(bytes.len().saturating_mul(16).max(4096));
            let mut raw = Vec::with_capacity(initial_cap);
            let mut pos = 12usize;
            let mut words_decoded = 0usize;
            while words_decoded < word_target {
                let tag_end = pos
                    .checked_add(4)
                    .ok_or_else(|| invalid("compressed grammar tag overflow"))?;
                let tag_bytes = bytes
                    .get(pos..tag_end)
                    .ok_or_else(|| invalid("truncated compressed grammar tag"))?;
                pos = tag_end;
                let tag =
                    u32::from_le_bytes([tag_bytes[0], tag_bytes[1], tag_bytes[2], tag_bytes[3]]);
                let count = (tag & 0x7fff_ffff) as usize;
                let next_words = words_decoded
                    .checked_add(count)
                    .ok_or_else(|| invalid("compressed grammar run overflow"))?;
                if count == 0 || next_words > word_target {
                    return Err(invalid("invalid compressed grammar run length"));
                }
                if tag & 0x8000_0000 != 0 {
                    let val_end = pos
                        .checked_add(4)
                        .ok_or_else(|| invalid("compressed repeat value overflow"))?;
                    let val_bytes = bytes
                        .get(pos..val_end)
                        .ok_or_else(|| invalid("truncated compressed grammar repeat value"))?;
                    pos = val_end;
                    let add_bytes = count
                        .checked_mul(4)
                        .ok_or_else(|| invalid("compressed repeat size overflow"))?;
                    if val_bytes == [0, 0, 0, 0] {
                        raw.resize(raw.len() + add_bytes, 0);
                    } else if val_bytes == [0xff, 0xff, 0xff, 0xff] {
                        raw.resize(raw.len() + add_bytes, 0xff);
                    } else {
                        for _ in 0..count {
                            raw.extend_from_slice(val_bytes);
                        }
                    }
                } else {
                    let byte_len = count
                        .checked_mul(4)
                        .ok_or_else(|| invalid("compressed literal overflow"))?;
                    let lit_end = pos
                        .checked_add(byte_len)
                        .ok_or_else(|| invalid("compressed literal end overflow"))?;
                    let slice = bytes
                        .get(pos..lit_end)
                        .ok_or_else(|| invalid("truncated compressed grammar literal"))?;
                    pos = lit_end;
                    raw.extend_from_slice(slice);
                }
                words_decoded = next_words;
            }
            if pos.checked_add(tail_len) != Some(bytes.len()) {
                return Err(invalid("trailing bytes in compressed grammar image"));
            }
            raw.extend_from_slice(&bytes[pos..]);
            // Disallow nested IRONOAK2 decompression to prevent recursive stack/memory bombs.
            return Self::from_ir1_bytes(&raw);
        }
        Self::from_ir1_bytes(bytes)
    }

    fn from_ir1_bytes(bytes: &[u8]) -> Result<Self, CompileError> {
        let invalid = |msg: &str| CompileError::InvalidGrammar(msg.into());
        if bytes.len() < 48 || (&bytes[..8] != b"IRONOAK1" && &bytes[..8] != b"ASASTG01") {
            return Err(invalid("invalid or truncated precompiled grammar header"));
        }
        let mut cursor = 8usize;
        let read_u32 = |buf: &[u8], pos: &mut usize| -> Result<u32, CompileError> {
            let end = pos
                .checked_add(4)
                .ok_or_else(|| invalid("unexpected EOF in precompiled grammar"))?;
            let slice = buf
                .get(*pos..end)
                .ok_or_else(|| invalid("unexpected EOF in precompiled grammar"))?;
            *pos = end;
            Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
        };
        let abi_version = read_u32(bytes, &mut cursor)?;
        let symbol_count = read_u32(bytes, &mut cursor)?;
        let terminal_count = read_u32(bytes, &mut cursor)?;
        let nonterminal_count = read_u32(bytes, &mut cursor)?;
        let state_count = read_u32(bytes, &mut cursor)?;
        let production_count = read_u32(bytes, &mut cursor)?;
        let lexer_state_count = read_u32(bytes, &mut cursor)?;
        let start_symbol = read_u32(bytes, &mut cursor)?;
        let mode_count = read_u32(bytes, &mut cursor)?;
        let symbol_ids_len = read_u32(bytes, &mut cursor)?;

        let expected_abi = match abi_version {
            ironoak_abi::ABI_VERSION if mode_count == 0 => ironoak_abi::ABI_VERSION,
            ironoak_abi::MODE_ABI_VERSION if mode_count != 0 => ironoak_abi::MODE_ABI_VERSION,
            ironoak_abi::CONTEXT_ABI_VERSION => ironoak_abi::CONTEXT_ABI_VERSION,
            ironoak_abi::AMBIGUITY_ABI_VERSION => ironoak_abi::AMBIGUITY_ABI_VERSION,
            ironoak_abi::PREFIX_ABI_VERSION => ironoak_abi::PREFIX_ABI_VERSION,
            _ => 0,
        };
        if abi_version != expected_abi
            || terminal_count < 2
            || nonterminal_count == 0
            || state_count == 0
            || lexer_state_count == 0
            || terminal_count.checked_add(nonterminal_count) != Some(symbol_count)
            || symbol_ids_len != symbol_count
            || start_symbol < terminal_count
            || start_symbol >= symbol_count
            || mode_count > ironoak_abi::MAX_LEXER_MODES
        {
            return Err(invalid(
                "precompiled grammar header metadata is inconsistent",
            ));
        }

        let mode_words = (terminal_count as usize)
            .checked_mul(2)
            .and_then(|n| n.checked_add(1))
            .and_then(|n| (mode_count as usize).checked_mul(n))
            .ok_or_else(|| invalid("table size overflow"))?;
        let table_words = (symbol_ids_len as usize)
            .checked_add(
                (lexer_state_count as usize)
                    .checked_mul(257)
                    .ok_or_else(|| invalid("table size overflow"))?,
            )
            .and_then(|n| {
                n.checked_add((state_count as usize).checked_mul(terminal_count as usize)?)
            })
            .and_then(|n| {
                n.checked_add((state_count as usize).checked_mul(nonterminal_count as usize)?)
            })
            .and_then(|n| n.checked_add((production_count as usize).checked_mul(2)?))
            .and_then(|n| n.checked_add((symbol_count as usize).checked_mul(2)?))
            .and_then(|n| n.checked_add(mode_words))
            .and_then(|n| n.checked_mul(4))
            .ok_or_else(|| invalid("table size overflow"))?;
        if table_words > bytes.len().saturating_sub(cursor) {
            return Err(invalid("truncated precompiled grammar tables"));
        }

        let mut symbol_ids = Vec::with_capacity(symbol_ids_len as usize);
        for _ in 0..symbol_ids_len {
            symbol_ids.push(read_u32(bytes, &mut cursor)?);
        }
        let lex_trans_len = (lexer_state_count as usize)
            .checked_mul(256)
            .ok_or_else(|| invalid("lexer transition count overflow"))?;
        let mut lex_transitions = Vec::with_capacity(lex_trans_len);
        for _ in 0..lex_trans_len {
            lex_transitions.push(read_u32(bytes, &mut cursor)?);
        }
        let mut lex_accepts = Vec::with_capacity(lexer_state_count as usize);
        for _ in 0..lexer_state_count {
            lex_accepts.push(read_u32(bytes, &mut cursor)?);
        }
        let actions_len = (state_count as usize)
            .checked_mul(terminal_count as usize)
            .ok_or_else(|| invalid("parse action count overflow"))?;
        let mut parse_actions = Vec::with_capacity(actions_len);
        for _ in 0..actions_len {
            parse_actions.push(read_u32(bytes, &mut cursor)? as i32);
        }
        let gotos_len = (state_count as usize)
            .checked_mul(nonterminal_count as usize)
            .ok_or_else(|| invalid("parse goto count overflow"))?;
        let mut parse_gotos = Vec::with_capacity(gotos_len);
        for _ in 0..gotos_len {
            parse_gotos.push(read_u32(bytes, &mut cursor)?);
        }
        let mut productions = Vec::with_capacity(production_count as usize);
        for _ in 0..production_count {
            let lhs = read_u32(bytes, &mut cursor)?;
            let rhs_len = read_u32(bytes, &mut cursor)?;
            productions.push(Production { lhs, rhs_len });
        }
        let mut symbol_flags = Vec::with_capacity(symbol_count as usize);
        for _ in 0..symbol_count {
            symbol_flags.push(read_u32(bytes, &mut cursor)?);
        }
        let mut name_storage = Vec::with_capacity(symbol_count as usize);
        for _ in 0..symbol_count {
            let len = read_u32(bytes, &mut cursor)? as usize;
            let end = cursor
                .checked_add(len)
                .ok_or_else(|| invalid("symbol name length overflow"))?;
            let raw = bytes
                .get(cursor..end)
                .ok_or_else(|| invalid("unexpected EOF in symbol names"))?;
            cursor = end;
            let s =
                std::str::from_utf8(raw).map_err(|_| invalid("symbol name is not valid UTF-8"))?;
            name_storage.push(Box::<str>::from(s));
        }
        let (mode_starts, mode_actions) = if mode_count == 0 {
            (None, None)
        } else {
            let mut starts = Vec::with_capacity(mode_count as usize);
            for _ in 0..mode_count {
                starts.push(read_u32(bytes, &mut cursor)?);
            }
            let mode_actions_len = (mode_count as usize)
                .checked_mul(terminal_count as usize)
                .ok_or_else(|| invalid("mode action count overflow"))?;
            let mut actions = Vec::with_capacity(mode_actions_len);
            for _ in 0..mode_actions_len {
                let operation = read_u32(bytes, &mut cursor)?;
                let target = read_u32(bytes, &mut cursor)?;
                actions.push(ModeAction { operation, target });
            }
            (
                Some(starts.into_boxed_slice()),
                Some(actions.into_boxed_slice()),
            )
        };
        // Validate core lexer, parser, symbol, production, and mode tables unconditionally.
        if lex_transitions
            .iter()
            .any(|&target| target != ironoak_abi::NONE && target >= lexer_state_count)
            || lex_accepts[0] != ironoak_abi::NONE
            || lex_accepts
                .iter()
                .any(|&sym| sym != ironoak_abi::NONE && (sym < 2 || sym >= terminal_count))
        {
            return Err(invalid("invalid lexer transition or accept table entry"));
        }
        let terms_usize = terminal_count as usize;
        for (idx, &action) in parse_actions.iter().enumerate() {
            let col = idx % terms_usize;
            if action == 0 {
                continue;
            }
            if action == ironoak_abi::ACCEPT {
                if col != 0 {
                    return Err(invalid("accept action on non-EOF terminal"));
                }
            } else if action > 0 {
                if col == 0 || (action as u32) > state_count {
                    return Err(invalid("invalid shift action in parse table"));
                }
            } else if action == i32::MIN || action.unsigned_abs() > production_count {
                return Err(invalid("invalid reduce action in parse table"));
            }
        }
        if parse_gotos
            .iter()
            .any(|&target| target != ironoak_abi::NONE && target >= state_count)
            || productions
                .iter()
                .any(|p| p.lhs < terminal_count || p.lhs >= symbol_count)
        {
            return Err(invalid("invalid goto or production table entry"));
        }
        let mut layout_counts = [0u32; 3];
        for (idx, &flags) in symbol_flags.iter().enumerate() {
            let special = flags & !(ironoak_abi::SYMBOL_NAMED | ironoak_abi::SYMBOL_SKIP);
            let reserved_or_nt = idx < 2 || idx >= terms_usize;
            if flags & !ironoak_abi::SYMBOL_FLAGS != 0
                || ((special != 0 || flags & ironoak_abi::SYMBOL_SKIP != 0) && reserved_or_nt)
                || (special != 0 && flags & ironoak_abi::SYMBOL_SKIP != 0)
                || special.count_ones() > 1
            {
                return Err(invalid("invalid symbol flags in precompiled grammar"));
            }
            if flags & ironoak_abi::SYMBOL_NEWLINE != 0 {
                layout_counts[0] += 1;
            }
            if flags & ironoak_abi::SYMBOL_INDENT != 0 {
                layout_counts[1] += 1;
            }
            if flags & ironoak_abi::SYMBOL_DEDENT != 0 {
                layout_counts[2] += 1;
            }
        }
        if !(layout_counts == [0, 0, 0] || layout_counts == [1, 1, 1]) {
            return Err(invalid("incomplete layout symbol flags"));
        }
        if let (Some(starts), Some(actions)) = (&mode_starts, &mode_actions) {
            if starts
                .iter()
                .any(|&s| s >= lexer_state_count || lex_accepts[s as usize] != ironoak_abi::NONE)
            {
                return Err(invalid("invalid lexer mode start state"));
            }
            for (idx, action) in actions.iter().enumerate() {
                let col = idx % terms_usize;
                let op = action.operation & ironoak_abi::MODE_OPERATION_MASK;
                let prefix = action.operation >> ironoak_abi::MODE_PREFIX_SHIFT;
                if col < 2 && (action.operation != 0 || action.target != 0) {
                    return Err(invalid("EOF/ERROR terminal cannot have a mode action"));
                }
                if op > ironoak_abi::MODE_BEGIN
                    || (col < 2 && prefix != 0)
                    || (matches!(op, ironoak_abi::MODE_PUSH | ironoak_abi::MODE_SWITCH)
                        && action.target >= mode_count)
                    || (op == ironoak_abi::MODE_ENTER
                        && ((action.target & 0xffff) >= mode_count
                            || (action.target >> 16) >= mode_count))
                    || (op == ironoak_abi::MODE_BEGIN && action.target > mode_count)
                    || (op == ironoak_abi::MODE_CAPTURE
                        && ((action.target & 0xe000_0000) != 0
                            || (action.target & 0xff) >= mode_count
                            || ((action.target >> 8) & 0xffff) < 2
                            || ((action.target >> 8) & 0xffff) >= terminal_count
                            || symbol_flags[((action.target >> 8) & 0xffff) as usize]
                                & ironoak_abi::SYMBOL_SKIP
                                != 0))
                    || (!matches!(
                        op,
                        ironoak_abi::MODE_PUSH
                            | ironoak_abi::MODE_SWITCH
                            | ironoak_abi::MODE_ENTER
                            | ironoak_abi::MODE_CAPTURE
                            | ironoak_abi::MODE_BEGIN
                    ) && action.target != 0)
                {
                    return Err(invalid("invalid lexer mode action in precompiled grammar"));
                }
            }
        }
        let (classifiers, reductions, scope_actions) = if matches!(
            abi_version,
            ironoak_abi::CONTEXT_ABI_VERSION
                | ironoak_abi::AMBIGUITY_ABI_VERSION
                | ironoak_abi::PREFIX_ABI_VERSION
        ) {
            let classifier_count = read_u32(bytes, &mut cursor)? as usize;
            let scope_count = (state_count as usize)
                .checked_mul(terminal_count as usize)
                .ok_or_else(|| invalid("scope action count overflow"))?;
            let needed = classifier_count
                .checked_add(
                    (production_count as usize)
                        .checked_mul(4)
                        .ok_or_else(|| invalid("context metadata size overflow"))?,
                )
                .and_then(|n| n.checked_add(scope_count))
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(|| invalid("context metadata size overflow"))?;
            if needed > bytes.len().saturating_sub(cursor) {
                return Err(invalid("truncated context metadata"));
            }
            let mut classifiers = Vec::with_capacity(classifier_count);
            for _ in 0..classifier_count {
                classifiers.push(read_u32(bytes, &mut cursor)?);
            }
            let mut reductions = Vec::with_capacity(production_count as usize);
            for _ in 0..production_count {
                reductions.push(ReductionAction {
                    operation: read_u32(bytes, &mut cursor)?,
                    child_index: read_u32(bytes, &mut cursor)?,
                    symbol: read_u32(bytes, &mut cursor)?,
                    count: read_u32(bytes, &mut cursor)?,
                });
            }
            let mut scope_actions = Vec::with_capacity(scope_count);
            for _ in 0..scope_count {
                scope_actions.push(read_u32(bytes, &mut cursor)?);
            }
            (
                Some(classifiers.into_boxed_slice()),
                Some(reductions.into_boxed_slice()),
                Some(scope_actions.into_boxed_slice()),
            )
        } else {
            (None, None, None)
        };
        let (conflict_lookup, conflicts, choices) = if matches!(
            abi_version,
            ironoak_abi::AMBIGUITY_ABI_VERSION | ironoak_abi::PREFIX_ABI_VERSION
        ) {
            let conflict_count = read_u32(bytes, &mut cursor)? as usize;
            let choice_count = read_u32(bytes, &mut cursor)? as usize;
            let lookup_len = (state_count as usize)
                .checked_mul(terminal_count as usize)
                .ok_or_else(|| invalid("ambiguity lookup size overflow"))?;
            let needed = lookup_len
                .checked_add(
                    conflict_count
                        .checked_mul(4)
                        .ok_or_else(|| invalid("ambiguity conflict table size overflow"))?,
                )
                .and_then(|n| n.checked_add(choice_count))
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(|| invalid("ambiguity table size overflow"))?;
            if needed > bytes.len().saturating_sub(cursor) {
                return Err(invalid("truncated ambiguity metadata"));
            }
            let mut lookup = Vec::with_capacity(lookup_len);
            for _ in 0..lookup_len {
                lookup.push(read_u32(bytes, &mut cursor)?);
            }
            let mut conflicts = Vec::with_capacity(conflict_count);
            for _ in 0..conflict_count {
                conflicts.push(ironoak_abi::ConflictCell {
                    state: read_u32(bytes, &mut cursor)?,
                    terminal: read_u32(bytes, &mut cursor)?,
                    first_choice: read_u32(bytes, &mut cursor)?,
                    choice_count: read_u32(bytes, &mut cursor)?,
                });
            }
            let mut choices = Vec::with_capacity(choice_count);
            for _ in 0..choice_count {
                choices.push(read_u32(bytes, &mut cursor)? as i32);
            }
            (
                Some(lookup.into_boxed_slice()),
                Some(conflicts.into_boxed_slice()),
                Some(choices.into_boxed_slice()),
            )
        } else {
            (None, None, None)
        };
        let prefix_alternatives = if abi_version == ironoak_abi::PREFIX_ABI_VERSION {
            let needed = (terminal_count as usize)
                .checked_mul(8)
                .ok_or_else(|| invalid("prefix map size overflow"))?;
            if needed > bytes.len().saturating_sub(cursor) {
                return Err(invalid("truncated prefix map"));
            }
            let mut alternatives = Vec::with_capacity(terminal_count as usize);
            for _ in 0..terminal_count {
                alternatives.push(PrefixAlternative {
                    symbol: read_u32(bytes, &mut cursor)?,
                    prefix_bytes: read_u32(bytes, &mut cursor)?,
                });
            }
            Some(alternatives.into_boxed_slice())
        } else {
            None
        };
        if let (Some(classifiers), Some(reductions)) = (&classifiers, &reductions) {
            let unique_classifiers: BTreeSet<_> = classifiers.iter().copied().collect();
            if productions
                .iter()
                .any(|production| production.lhs < terminal_count || production.lhs >= symbol_count)
                || unique_classifiers.len() != classifiers.len()
                || classifiers.iter().any(|&id| {
                    id < 2
                        || id >= terminal_count
                        || symbol_flags[id as usize] & ironoak_abi::SYMBOL_SKIP != 0
                })
                || reductions.iter().zip(productions.iter()).any(
                    |(action, production)| match action.operation {
                        ironoak_abi::REDUCE_NONE => {
                            action.child_index != 0 || action.symbol != 0 || action.count != 0
                        }
                        ironoak_abi::REDUCE_BIND => {
                            action.child_index >= production.rhs_len
                                || action.symbol < 2
                                || action.symbol >= terminal_count
                                || symbol_flags[action.symbol as usize] & ironoak_abi::SYMBOL_SKIP
                                    != 0
                                || action.count != 0
                        }
                        ironoak_abi::REDUCE_POP => {
                            action.count == 0
                                || action.count > u16::MAX as u32
                                || action.child_index != 0
                                || action.symbol != 0
                        }
                        _ => true,
                    },
                )
            {
                return Err(invalid("invalid context metadata entry"));
            }
            let scope_actions = scope_actions.as_ref().expect("ABI3 scope table");
            if scope_actions
                .iter()
                .zip(parse_actions.iter())
                .any(|(&event, &action)| {
                    event != 0 && (action <= 0 || action == ironoak_abi::ACCEPT)
                })
            {
                return Err(invalid("scope action is not attached to a shift"));
            }
        }
        if matches!(
            abi_version,
            ironoak_abi::AMBIGUITY_ABI_VERSION | ironoak_abi::PREFIX_ABI_VERSION
        ) {
            let (Some(_), Some(_), Some(_), Some(lookup), Some(conflicts), Some(choices)) = (
                &classifiers,
                &reductions,
                &scope_actions,
                &conflict_lookup,
                &conflicts,
                &choices,
            ) else {
                return Err(invalid("missing ABI4 metadata"));
            };
            let mut expected_lookup = vec![0u32; actions_len];
            let mut valid = !conflicts.is_empty()
                || (abi_version == ironoak_abi::PREFIX_ABI_VERSION && choices.is_empty());
            for (index, cell) in conflicts.iter().enumerate() {
                let slot = (cell.state as usize)
                    .checked_mul(terminal_count as usize)
                    .and_then(|row| row.checked_add(cell.terminal as usize));
                let Some(slot) =
                    slot.filter(|_| cell.state < state_count && cell.terminal < terminal_count)
                else {
                    valid = false;
                    continue;
                };
                let end = (cell.first_choice as usize).checked_add(cell.choice_count as usize);
                if cell.choice_count < 2
                    || end.is_none_or(|end| end > choices.len())
                    || expected_lookup[slot] != 0
                {
                    valid = false;
                    continue;
                }
                expected_lookup[slot] = index as u32 + 1;
                let range = cell.first_choice as usize..end.unwrap();
                let alternatives = &choices[range];
                if alternatives[0] != parse_actions[slot]
                    || alternatives
                        .iter()
                        .enumerate()
                        .any(|(choice_index, &action)| {
                            alternatives[..choice_index].contains(&action)
                                || action == 0
                                || action == ironoak_abi::ACCEPT
                                || (action > 0
                                    && (action as u32 > state_count
                                        || cell.terminal == ironoak_abi::EOF))
                                || (action < 0
                                    && (-i64::from(action) - 1) >= production_count as i64)
                        })
                {
                    valid = false;
                }
            }
            if lookup.as_ref() != expected_lookup.as_slice() || !valid {
                return Err(invalid("invalid or unsupported ABI4 ambiguity metadata"));
            }
        }
        if let Some(alternatives) = &prefix_alternatives {
            validate_prefix_alternatives(
                alternatives,
                &symbol_flags,
                classifiers.as_deref().expect("ABI5 classifiers"),
                reductions.as_deref().expect("ABI5 reduction actions"),
                mode_actions.as_deref(),
            )?;
        }
        if cursor != bytes.len() {
            return Err(invalid("trailing bytes in precompiled grammar"));
        }

        let lex_transitions = lex_transitions.into_boxed_slice();
        let lex_accepts = lex_accepts.into_boxed_slice();
        let parse_actions = parse_actions.into_boxed_slice();
        let parse_gotos = parse_gotos.into_boxed_slice();
        let productions = productions.into_boxed_slice();
        let symbol_flags = symbol_flags.into_boxed_slice();
        let name_storage = name_storage.into_boxed_slice();
        let symbol_names: Box<[_]> = name_storage
            .iter()
            .map(|name| SymbolName {
                data: name.as_ptr(),
                len: name.len(),
            })
            .collect();
        let abi = Box::new(Grammar {
            abi_version,
            symbol_count,
            terminal_count,
            nonterminal_count,
            state_count,
            production_count,
            lexer_state_count,
            start_symbol,
            lex_transitions: lex_transitions.as_ptr(),
            lex_accepts: lex_accepts.as_ptr(),
            parse_actions: parse_actions.as_ptr(),
            parse_gotos: parse_gotos.as_ptr(),
            productions: productions.as_ptr(),
            symbol_flags: symbol_flags.as_ptr(),
            symbol_names: symbol_names.as_ptr(),
        });
        let mode_abi = mode_starts
            .as_ref()
            .zip(mode_actions.as_ref())
            .map(|(starts, actions)| {
                Box::new(ModeGrammar {
                    common: copy_grammar(&abi),
                    mode_count,
                    reserved: 0,
                    mode_start_states: starts.as_ptr(),
                    mode_actions: actions.as_ptr(),
                })
            });
        let classifiers = classifiers.unwrap_or_default();
        let reductions = reductions.unwrap_or_default();
        let scope_actions = scope_actions.unwrap_or_default();
        let context_abi = matches!(
            abi_version,
            ironoak_abi::CONTEXT_ABI_VERSION
                | ironoak_abi::AMBIGUITY_ABI_VERSION
                | ironoak_abi::PREFIX_ABI_VERSION
        )
        .then(|| {
            let modes = ModeGrammar {
                common: copy_grammar(&abi),
                mode_count,
                reserved: 0,
                mode_start_states: mode_starts
                    .as_ref()
                    .map_or(std::ptr::null(), |v| v.as_ptr()),
                mode_actions: mode_actions
                    .as_ref()
                    .map_or(std::ptr::null(), |v| v.as_ptr()),
            };
            Box::new(ContextGrammar {
                modes,
                classifier_count: classifiers.len() as u32,
                reserved: 0,
                classifiers: classifiers.as_ptr(),
                reduction_actions: reductions.as_ptr(),
                scope_actions: scope_actions.as_ptr(),
            })
        });
        let conflict_lookup = conflict_lookup.unwrap_or_default();
        let conflicts = conflicts.unwrap_or_default();
        let choices = choices.unwrap_or_default();
        let ambiguity_abi = matches!(
            abi_version,
            ironoak_abi::AMBIGUITY_ABI_VERSION | ironoak_abi::PREFIX_ABI_VERSION
        )
        .then(|| {
            Box::new(AmbiguityGrammar {
                context: copy_context(context_abi.as_ref().expect("ABI4 context metadata")),
                conflict_count: conflicts.len() as u32,
                choice_count: choices.len() as u32,
                conflict_lookup: conflict_lookup.as_ptr(),
                conflicts: conflicts.as_ptr(),
                choices: choices.as_ptr(),
            })
        });
        let prefix_abi = prefix_alternatives.as_ref().map(|alternatives| {
            Box::new(PrefixGrammar {
                ambiguity: copy_ambiguity(ambiguity_abi.as_ref().expect("ABI5 ambiguity metadata")),
                prefix_alternatives: alternatives.as_ptr(),
            })
        });
        Ok(Self {
            abi,
            mode_abi,
            context_abi,
            ambiguity_abi,
            prefix_abi,
            _prefix_alternatives: prefix_alternatives,
            _classifiers: classifiers,
            _reduction_actions: reductions,
            _scope_actions: scope_actions,
            _conflict_lookup: conflict_lookup,
            _conflicts: conflicts,
            _choices: choices,
            _mode_starts: mode_starts,
            _mode_actions: mode_actions,
            symbol_ids: symbol_ids.into_boxed_slice(),
            _lex_transitions: lex_transitions,
            _lex_accepts: lex_accepts,
            _parse_actions: parse_actions,
            _parse_gotos: parse_gotos,
            _productions: productions,
            _symbol_flags: symbol_flags,
            _symbol_names: symbol_names,
            _name_storage: name_storage,
        })
    }
}

fn validate_prefix_alternatives(
    alternatives: &[PrefixAlternative],
    symbol_flags: &[u32],
    classifiers: &[u32],
    reductions: &[ReductionAction],
    mode_actions: Option<&[ModeAction]>,
) -> Result<(), CompileError> {
    let invalid = |message: &str| CompileError::InvalidGrammar(message.into());
    let terminal_count = alternatives.len();
    if terminal_count < 2
        || symbol_flags.len() < terminal_count
        || symbol_flags.iter().any(|&flags| {
            flags
                & (ironoak_abi::SYMBOL_NEWLINE
                    | ironoak_abi::SYMBOL_INDENT
                    | ironoak_abi::SYMBOL_DEDENT)
                != 0
        })
    {
        return Err(invalid(
            "prefix alternatives do not support layout grammars",
        ));
    }
    let mut name_terminals: BTreeSet<_> = classifiers.iter().copied().collect();
    name_terminals.extend(reductions.iter().filter_map(|action| {
        (action.operation == ironoak_abi::REDUCE_BIND).then_some(action.symbol)
    }));
    let supported = |id: usize| {
        id >= 2
            && id < terminal_count
            && symbol_flags[id] & !ironoak_abi::SYMBOL_NAMED == 0
            && !name_terminals.contains(&(id as u32))
    };
    let mut enabled = false;
    for (raw, alternative) in alternatives.iter().enumerate() {
        if *alternative == PrefixAlternative::default() {
            continue;
        }
        enabled = true;
        let replacement = alternative.symbol as usize;
        if !supported(raw)
            || !supported(replacement)
            || raw == replacement
            || alternative.prefix_bytes == 0
            || alternative.prefix_bytes == u32::MAX
            || alternatives[replacement] != PrefixAlternative::default()
            || mode_actions.is_some_and(|actions| {
                actions.chunks_exact(terminal_count).any(|row| {
                    row[raw] != ModeAction::default() || row[replacement] != ModeAction::default()
                })
            })
        {
            return Err(invalid("invalid or unsupported prefix alternative"));
        }
    }
    if !enabled {
        return Err(invalid("prefix map has no enabled alternatives"));
    }
    Ok(())
}

fn copy_grammar(grammar: &Grammar) -> Grammar {
    Grammar {
        abi_version: grammar.abi_version,
        symbol_count: grammar.symbol_count,
        terminal_count: grammar.terminal_count,
        nonterminal_count: grammar.nonterminal_count,
        state_count: grammar.state_count,
        production_count: grammar.production_count,
        lexer_state_count: grammar.lexer_state_count,
        start_symbol: grammar.start_symbol,
        lex_transitions: grammar.lex_transitions,
        lex_accepts: grammar.lex_accepts,
        parse_actions: grammar.parse_actions,
        parse_gotos: grammar.parse_gotos,
        productions: grammar.productions,
        symbol_flags: grammar.symbol_flags,
        symbol_names: grammar.symbol_names,
    }
}

fn copy_context(grammar: &ContextGrammar) -> ContextGrammar {
    ContextGrammar {
        modes: ModeGrammar {
            common: copy_grammar(&grammar.modes.common),
            mode_count: grammar.modes.mode_count,
            reserved: grammar.modes.reserved,
            mode_start_states: grammar.modes.mode_start_states,
            mode_actions: grammar.modes.mode_actions,
        },
        classifier_count: grammar.classifier_count,
        reserved: grammar.reserved,
        classifiers: grammar.classifiers,
        reduction_actions: grammar.reduction_actions,
        scope_actions: grammar.scope_actions,
    }
}

fn copy_ambiguity(grammar: &AmbiguityGrammar) -> AmbiguityGrammar {
    AmbiguityGrammar {
        context: copy_context(&grammar.context),
        conflict_count: grammar.conflict_count,
        choice_count: grammar.choice_count,
        conflict_lookup: grammar.conflict_lookup,
        conflicts: grammar.conflicts,
        choices: grammar.choices,
    }
}

fn compile_mode_lexers(
    modes: &[ModeDeclaration],
    order: &[usize],
    declarations: &[Declaration],
    symbol_ids: &[u32],
    limits: &Limits,
) -> Result<(lexer::Tables, Vec<u32>), CompileError> {
    let terminal_count = order
        .iter()
        .take_while(|&&index| !matches!(declarations[index].kind, Kind::Nonterminal))
        .count();
    let mut transitions = Vec::new();
    let mut accepts = Vec::new();
    let mut starts = Vec::with_capacity(modes.len());
    for mode in modes {
        let tokens: Vec<_> = order[..terminal_count]
            .iter()
            .filter_map(|&index| {
                if !mode.active.contains(&index) {
                    return None;
                }
                match &declarations[index].kind {
                    Kind::Terminal(pattern) => Some((
                        symbol_ids[index],
                        declarations[index].name.as_str(),
                        pattern,
                    )),
                    _ => None,
                }
            })
            .collect();
        let tables = lexer::compile(&tokens, limits)?;
        let offset = u32::try_from(accepts.len()).map_err(|_| CompileError::LimitExceeded {
            resource: "DFA states",
            limit: limits.max_dfa_states,
        })?;
        starts.push(offset);
        for transition in tables.transitions {
            transitions.push(if transition == ironoak_abi::NONE {
                transition
            } else {
                transition
                    .checked_add(offset)
                    .ok_or(CompileError::LimitExceeded {
                        resource: "DFA states",
                        limit: limits.max_dfa_states,
                    })?
            });
        }
        accepts.extend(tables.accepts);
        check_limit(
            accepts.len(),
            limits.max_dfa_states.min(u32::MAX as usize),
            "DFA states",
        )?;
        check_table(accepts.len(), 256, limits)?;
    }
    Ok((
        lexer::Tables {
            transitions,
            accepts,
        },
        starts,
    ))
}

fn check_limit(count: usize, limit: usize, resource: &'static str) -> Result<(), CompileError> {
    if count > limit {
        Err(CompileError::LimitExceeded { resource, limit })
    } else {
        Ok(())
    }
}

fn check_table(rows: usize, columns: usize, limits: &Limits) -> Result<usize, CompileError> {
    let entries = rows
        .checked_mul(columns)
        .ok_or(CompileError::LimitExceeded {
            resource: "table entries",
            limit: limits.max_table_entries,
        })?;
    check_limit(entries, limits.max_table_entries, "table entries")?;
    Ok(entries)
}

#[cfg(test)]
mod tests;
