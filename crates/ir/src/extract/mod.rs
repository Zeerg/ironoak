//! Polyglot CST -> Unified Semantic IR lowering for all 23 Ironoak languages.

mod c_family;
mod data_markup;
mod go;
mod jvm_clr;
mod kotlin_swift;
mod php;
mod python;
mod ruby;
mod rust;
mod shell_asm;
mod typescript;

use ironoak::{NodeRef, Tree};

use crate::cfg::{BlockId, BlockKind, EdgeKind, FunctionCfg};
use crate::model::{
    ArgExpr, Binding, BindingId, BindingKind, CallId, CallSite, FileId, FileIr, Import, ImportId,
    ImportKind, ImportedName, Scope, ScopeId, ScopeKind, Span, StringLiteral, Symbol, SymbolId,
    SymbolKind, SymbolModifiers, Visibility,
};

/// Lower an already-parsed Ironoak [`Tree`] into a [`FileIr`].
pub fn lower_tree(
    file: FileId,
    path: impl Into<String>,
    language: &'static str,
    tree: &Tree<'_>,
) -> FileIr {
    let path = path.into();
    let mut ctx = ExtractCtx::new(file, path, language, tree);
    let root = tree.root();
    match language {
        "rust" => rust::extract(&mut ctx, root),
        "python" => python::extract(&mut ctx, root),
        "typescript" | "javascript" => typescript::extract(&mut ctx, root),
        "go" => go::extract(&mut ctx, root),
        "c" | "cpp" => c_family::extract(&mut ctx, root),
        "java" | "csharp" => jvm_clr::extract(&mut ctx, root),
        "php" | "php_only" => php::extract(&mut ctx, root),
        "bash" => shell_asm::extract_bash(&mut ctx, root),
        "asm" => shell_asm::extract_asm(&mut ctx, root),
        "sql" => data_markup::extract_sql(&mut ctx, root),
        "hcl" => data_markup::extract_hcl(&mut ctx, root),
        "toml" => data_markup::extract_toml(&mut ctx, root),
        "json" => data_markup::extract_json(&mut ctx, root),
        "html" => data_markup::extract_html(&mut ctx, root),
        "yaml" => data_markup::extract_yaml(&mut ctx, root),
        "dockerfile" => data_markup::extract_dockerfile(&mut ctx, root),
        "ruby" => ruby::extract(&mut ctx, root),
        "kotlin" => kotlin_swift::extract_kotlin(&mut ctx, root),
        "swift" => kotlin_swift::extract_swift(&mut ctx, root),
        _ => {}
    }
    ctx.finish()
}

/// Shared mutable lowering context passed through every language extractor.
pub(crate) struct ExtractCtx<'t, 'g> {
    pub(crate) file: FileId,
    pub(crate) tree: &'t Tree<'g>,
    pub(crate) ir: FileIr,
    scope_stack: Vec<ScopeId>,
    symbol_stack: Vec<SymbolId>,
    qualifier_stack: Vec<String>,
    pub(crate) unsafe_depth: u32,
    sep: &'static str,
}

impl<'t, 'g> ExtractCtx<'t, 'g> {
    fn new(file: FileId, path: String, language: &'static str, tree: &'t Tree<'g>) -> Self {
        let root_span = span_of(file, tree, tree.root());
        let file_scope = Scope {
            id: ScopeId(0),
            kind: ScopeKind::File,
            parent: None,
            owner: None,
            span: root_span,
        };
        let sep = match language {
            "rust" | "cpp" | "php" | "php_only" => "::",
            _ => ".",
        };
        let ir = FileIr {
            file,
            path,
            language,
            byte_len: tree.source().len(),
            parse_errors: tree.statistics().errors,
            scopes: vec![file_scope],
            symbols: Vec::new(),
            imports: Vec::new(),
            calls: Vec::new(),
            bindings: Vec::new(),
            strings: Vec::new(),
            cfgs: Vec::new(),
        };
        Self {
            file,
            tree,
            ir,
            scope_stack: vec![ScopeId(0)],
            symbol_stack: Vec::new(),
            qualifier_stack: Vec::new(),
            unsafe_depth: 0,
            sep,
        }
    }

    fn finish(mut self) -> FileIr {
        // Attach enclosing calls to string literals that fall directly inside a call's byte span.
        for s in &mut self.ir.strings {
            if s.enclosing_call.is_none() {
                // Pick the innermost call containing this string literal.
                let mut best: Option<(u32, CallId)> = None;
                for call in &self.ir.calls {
                    if call.span.start_byte <= s.span.start_byte
                        && s.span.end_byte <= call.span.end_byte
                    {
                        let len = call.span.byte_len();
                        if best.is_none_or(|(b_len, _)| len < b_len) {
                            best = Some((len, call.id));
                        }
                    }
                }
                if let Some((_, cid)) = best {
                    s.enclosing_call = Some(cid);
                }
            }
        }
        self.ir
    }

    pub(crate) fn span(&self, node: NodeRef<'t, 'g>) -> Span {
        span_of(self.file, self.tree, node)
    }

    pub(crate) fn text(&self, node: NodeRef<'t, 'g>) -> &'t str {
        std::str::from_utf8(node.text()).unwrap_or("")
    }

    pub(crate) fn current_scope(&self) -> ScopeId {
        *self.scope_stack.last().unwrap_or(&ScopeId(0))
    }

    pub(crate) fn current_symbol(&self) -> Option<SymbolId> {
        self.symbol_stack.last().copied()
    }

    pub(crate) fn push_scope(
        &mut self,
        kind: ScopeKind,
        owner: Option<SymbolId>,
        span: Span,
    ) -> ScopeId {
        let id = ScopeId(self.ir.scopes.len() as u32);
        let parent = Some(self.current_scope());
        self.ir.scopes.push(Scope {
            id,
            kind,
            parent,
            owner,
            span,
        });
        self.scope_stack.push(id);
        id
    }

    pub(crate) fn pop_scope(&mut self) {
        if self.scope_stack.len() > 1 {
            self.scope_stack.pop();
        }
    }

    pub(crate) fn push_symbol_context(&mut self, id: SymbolId, qualifier: String) {
        self.symbol_stack.push(id);
        if !qualifier.is_empty() {
            self.qualifier_stack.push(qualifier);
        } else {
            self.qualifier_stack.push(String::new());
        }
    }

    pub(crate) fn pop_symbol_context(&mut self) {
        self.symbol_stack.pop();
        self.qualifier_stack.pop();
    }

    pub(crate) fn qualified_name(&self, name: &str) -> String {
        let mut parts: Vec<&str> = self
            .qualifier_stack
            .iter()
            .filter(|q| !q.is_empty())
            .map(String::as_str)
            .collect();
        parts.push(name);
        parts.join(self.sep)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit_symbol(
        &mut self,
        kind: SymbolKind,
        name: String,
        visibility: Visibility,
        modifiers: SymbolModifiers,
        span: Span,
        name_span: Span,
        params: Vec<String>,
        return_type: Option<String>,
        attributes: Vec<String>,
    ) -> SymbolId {
        let id = SymbolId(self.ir.symbols.len() as u32);
        let qualified_name = self.qualified_name(&name);
        let scope = self.current_scope();
        let parent = self.current_symbol();
        self.ir.symbols.push(Symbol {
            id,
            kind,
            name,
            qualified_name,
            visibility,
            modifiers,
            scope,
            parent,
            span,
            name_span,
            params,
            return_type,
            attributes,
        });
        id
    }

    pub(crate) fn emit_import(
        &mut self,
        kind: ImportKind,
        module: String,
        names: Vec<ImportedName>,
        span: Span,
    ) -> ImportId {
        let id = ImportId(self.ir.imports.len() as u32);
        self.ir.imports.push(Import {
            id,
            kind,
            module,
            names,
            scope: self.current_scope(),
            span,
        });
        id
    }

    pub(crate) fn emit_call(
        &mut self,
        callee: String,
        args: Vec<ArgExpr>,
        span: Span,
        is_method: bool,
    ) -> CallId {
        let (receiver, callee_name) = split_callee(&callee);
        let id = CallId(self.ir.calls.len() as u32);
        self.ir.calls.push(CallSite {
            id,
            callee,
            callee_name,
            receiver,
            args,
            enclosing_symbol: self.current_symbol(),
            scope: self.current_scope(),
            span,
            in_unsafe: self.unsafe_depth > 0,
            is_method,
        });
        id
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn emit_binding(
        &mut self,
        name: String,
        kind: BindingKind,
        rhs_text: String,
        rhs_identifiers: Vec<String>,
        rhs_literal: Option<String>,
        rhs_call: Option<CallId>,
        span: Span,
    ) -> BindingId {
        let id = BindingId(self.ir.bindings.len() as u32);
        self.ir.bindings.push(Binding {
            id,
            name,
            kind,
            rhs_text,
            rhs_identifiers,
            rhs_literal,
            rhs_call,
            enclosing_symbol: self.current_symbol(),
            scope: self.current_scope(),
            span,
        });
        id
    }

    pub(crate) fn emit_string(&mut self, node: NodeRef<'t, 'g>) {
        let raw = self.text(node);
        let value = unquote_string(raw);
        self.ir.strings.push(StringLiteral {
            value,
            raw: raw.to_string(),
            span: self.span(node),
            enclosing_symbol: self.current_symbol(),
            enclosing_call: None,
        });
    }

    /// Build a structured intra-procedural CFG for a function/method symbol over its body CST node.
    /// Must be called *after* lowering the body so bindings and calls are already populated in `self.ir`.
    pub(crate) fn build_function_cfg(&mut self, symbol: SymbolId, body: NodeRef<'t, 'g>) {
        let body_span = self.span(body);
        let mut cfg = FunctionCfg::new(symbol, body_span);
        let start_block = cfg.add_block(BlockKind::Basic, body_span);
        cfg.connect(cfg.entry, start_block, EdgeKind::Fallthrough);

        // Collect all bindings & calls belonging to this symbol, sorted by byte offset.
        let sym_bindings: Vec<(u32, u32, BindingId)> = self
            .ir
            .bindings
            .iter()
            .filter(|b| b.enclosing_symbol == Some(symbol) && b.kind != BindingKind::Param)
            .map(|b| (b.span.start_byte, b.span.end_byte, b.id))
            .collect();
        let sym_calls: Vec<(u32, u32, CallId)> = self
            .ir
            .calls
            .iter()
            .filter(|c| c.enclosing_symbol == Some(symbol))
            .map(|c| (c.span.start_byte, c.span.end_byte, c.id))
            .collect();

        let last_block =
            self.lower_cfg_node(&mut cfg, start_block, body, &sym_bindings, &sym_calls);
        if let Some(last) = last_block {
            cfg.connect(last, cfg.exit, EdgeKind::Fallthrough);
        }

        // Populate per-block defs/uses summary from attached bindings/calls.
        for block in &mut cfg.blocks {
            for &bid in &block.bindings {
                if let Some(b) = self.ir.bindings.get(bid.0 as usize) {
                    if !block.defs.contains(&b.name) {
                        block.defs.push(b.name.clone());
                    }
                    for id in &b.rhs_identifiers {
                        if !block.uses.contains(id) {
                            block.uses.push(id.clone());
                        }
                    }
                }
            }
            for &cid in &block.calls {
                if let Some(c) = self.ir.calls.get(cid.0 as usize) {
                    for arg in &c.args {
                        for id in &arg.identifiers {
                            if !block.uses.contains(id) {
                                block.uses.push(id.clone());
                            }
                        }
                    }
                }
            }
        }

        self.ir.cfgs.push(cfg);
    }

    fn lower_cfg_node(
        &self,
        cfg: &mut FunctionCfg,
        cur: BlockId,
        node: NodeRef<'t, 'g>,
        bindings: &[(u32, u32, BindingId)],
        calls: &[(u32, u32, CallId)],
    ) -> Option<BlockId> {
        let kind = node.kind();
        let span = self.span(node);

        if is_branch_kind(kind) {
            let cond_blk = cfg.add_block(BlockKind::Branch, span);
            cfg.connect(cur, cond_blk, EdgeKind::Fallthrough);
            let merge_blk = cfg.add_block(BlockKind::Basic, span);

            let mut branch_bodies = Vec::new();
            let mut has_else = false;
            for child in node.children() {
                let ck = child.kind();
                if ck.contains("else") {
                    has_else = true;
                }
                if is_block_container(ck)
                    || ck.contains("else")
                    || ck.contains("arm")
                    || ck.contains("case")
                {
                    branch_bodies.push(child);
                }
            }
            if branch_bodies.is_empty() {
                attach_events_in_span(cfg.block_mut(cond_blk), span, bindings, calls);
                cfg.connect(cond_blk, merge_blk, EdgeKind::TrueBranch);
                cfg.connect(cond_blk, merge_blk, EdgeKind::FalseBranch);
                return Some(merge_blk);
            }
            // Attach condition events (before first branch body).
            let first_body_start = branch_bodies[0].byte_range().start as u32;
            let cond_span = Span {
                end_byte: first_body_start,
                ..span
            };
            attach_events_in_span(cfg.block_mut(cond_blk), cond_span, bindings, calls);

            for (i, body) in branch_bodies.into_iter().enumerate() {
                let b_span = self.span(body);
                let b_blk = cfg.add_block(BlockKind::Basic, b_span);
                let edge = if i == 0 {
                    EdgeKind::TrueBranch
                } else {
                    EdgeKind::FalseBranch
                };
                cfg.connect(cond_blk, b_blk, edge);
                if let Some(end_blk) = self.lower_cfg_node(cfg, b_blk, body, bindings, calls) {
                    cfg.connect(end_blk, merge_blk, EdgeKind::Fallthrough);
                }
            }
            if !has_else {
                cfg.connect(cond_blk, merge_blk, EdgeKind::FalseBranch);
            }
            return Some(merge_blk);
        }

        if is_loop_kind(kind) {
            let hdr = cfg.add_block(BlockKind::LoopHeader, span);
            cfg.connect(cur, hdr, EdgeKind::Fallthrough);
            let body_blk = cfg.add_block(BlockKind::Basic, span);
            let exit_blk = cfg.add_block(BlockKind::Basic, span);
            cfg.connect(hdr, body_blk, EdgeKind::TrueBranch);
            cfg.connect(hdr, exit_blk, EdgeKind::FalseBranch);
            attach_events_in_span(cfg.block_mut(body_blk), span, bindings, calls);
            cfg.connect(body_blk, hdr, EdgeKind::LoopBack);
            return Some(exit_blk);
        }

        if is_return_node(node) {
            let ret_blk = cfg.add_block(BlockKind::Return, span);
            cfg.connect(cur, ret_blk, EdgeKind::Fallthrough);
            attach_events_in_span(cfg.block_mut(ret_blk), span, bindings, calls);
            cfg.connect(ret_blk, cfg.exit, EdgeKind::Return);
            return None;
        }

        // Flatten left/right-recursive statement spines iteratively so 10,000-statement functions
        // use O(nesting_depth) call stack instead of O(statement_count).
        if is_stmt_wrapper_kind(kind) {
            let mut active = cur;
            for child in flatten_stmt_wrappers(node) {
                active = self.lower_cfg_node(cfg, active, child, bindings, calls)?;
            }
            return Some(active);
        }

        // Leaf statement/expression: attach any bindings and calls contained in this node.
        attach_events_in_span(cfg.block_mut(cur), span, bindings, calls);
        Some(cur)
    }

    /// Find the most recent CallId emitted inside a CST node's byte range (used to link `rhs_call`).
    pub(crate) fn last_call_in(&self, node: NodeRef<'t, 'g>) -> Option<CallId> {
        let range = node.byte_range();
        let start = range.start as u32;
        let end = range.end as u32;
        self.ir
            .calls
            .iter()
            .rev()
            .find(|c| c.span.start_byte >= start && c.span.end_byte <= end)
            .map(|c| c.id)
    }
}

fn attach_events_in_span(
    block: &mut crate::cfg::BasicBlock,
    span: Span,
    bindings: &[(u32, u32, BindingId)],
    calls: &[(u32, u32, CallId)],
) {
    for &(s, e, bid) in bindings {
        if s >= span.start_byte && e <= span.end_byte && !block.bindings.contains(&bid) {
            block.bindings.push(bid);
        }
    }
    for &(s, e, cid) in calls {
        if s >= span.start_byte && e <= span.end_byte && !block.calls.contains(&cid) {
            block.calls.push(cid);
        }
    }
}

fn is_branch_kind(kind: &str) -> bool {
    matches!(
        kind,
        "if_statement"
            | "if_expression"
            | "unmatched_if_statement"
            | "matched_if_statement"
            | "match_expression"
            | "switch_statement"
            | "selection_statement"
            | "try_statement"
    )
}

fn is_loop_kind(kind: &str) -> bool {
    matches!(
        kind,
        "while_statement"
            | "while_expression"
            | "for_statement"
            | "for_expression"
            | "unmatched_for_statement"
            | "loop_expression"
            | "iteration_statement"
            | "do_statement"
            | "foreach_statement"
    )
}

fn is_return_node(node: NodeRef<'_, '_>) -> bool {
    let kind = node.kind();
    if matches!(
        kind,
        "return_statement" | "return_stmt" | "throw_statement" | "raise_statement"
    ) {
        return true;
    }
    // Python wraps `return` / `raise` inside `(simple_statement (return) ...)`
    if kind == "simple_statement" {
        return node
            .children()
            .next()
            .is_some_and(|c| matches!(c.kind(), "return" | "raise" | "throw"));
    }
    false
}

fn is_block_container(kind: &str) -> bool {
    matches!(
        kind,
        "block"
            | "statement_block"
            | "compound_statement"
            | "suite"
            | "strict_suite"
            | "brace_group"
    )
}

fn is_stmt_wrapper_kind(kind: &str) -> bool {
    is_block_container(kind)
        || matches!(
            kind,
            "statements"
                | "statement_list"
                | "statement_sequence"
                | "statements_body"
                | "statements_open"
                | "statements_sep"
                | "statement"
                | "nonempty_statement"
                | "matched_statement"
                | "unconditional_matched_statement"
                | "unmatched_statement"
                | "control_statement"
                | "non_control_statement"
                | "non_if_statement"
                | "block_items"
                | "simple_statement"
                | "small_statements"
                | "closed_statement"
                | "open_statement"
                | "statement_node"
                | "block_tail"
                | "block_continuation"
                | "else_clause"
                | "elif_clauses"
                | "elif_clause"
        )
}

fn flatten_stmt_wrappers<'t, 'g>(root: NodeRef<'t, 'g>) -> Vec<NodeRef<'t, 'g>> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(cur) = stack.pop() {
        if is_stmt_wrapper_kind(cur.kind()) && !is_return_node(cur) {
            let mut kids: Vec<_> = cur.children().collect();
            kids.reverse();
            stack.extend(kids);
        } else {
            out.push(cur);
        }
    }
    out
}

pub(crate) fn is_list_spine(kind: &str) -> bool {
    matches!(
        kind,
        "items"
            | "statements"
            | "stmt_list"
            | "statement_list"
            | "statement_sequence"
            | "statements_body"
            | "statements_open"
            | "statements_sep"
            | "top_items"
            | "top_level_items"
            | "type_declarations"
            | "class_members"
            | "class_members_body"
            | "class_body"
            | "field_declaration_list"
            | "field_declarations"
            | "fields"
            | "declaration_list"
            | "namespace_members"
            | "members"
            | "body_items"
            | "block_items"
            | "body_tail"
            | "list"
            | "contents"
            | "pairs"
            | "elements"
            | "entries"
            | "small_statements"
            | "and_or"
            | "pipeline"
            | "pipeline_stages"
            | "block_continuation"
            | "expression_sequence"
            | "tuple_elements"
            | "array_elements"
            | "object_members"
            | "argument_list"
            | "argument_expression_list"
            | "parameter_list"
            | "parameter_type_list"
            | "block_item_list"
            | "initializer_list"
            | "enumerator_list"
            | "struct_declaration_list"
            | "init_declarator_list"
            | "nodes"
            | "children"
            | "attributes"
            | "sep_list"
            | "additive_expression"
            | "statement_additive_expression"
            | "logical_or_expression"
            | "statement_logical_or_expression"
            | "logical_and_expression"
            | "statement_logical_and_expression"
    )
}

/// Flattens a left- or right-recursive CST spine iteratively in source order (`O(1)` stack depth).
pub(crate) fn flatten_spine<'t, 'g>(root: NodeRef<'t, 'g>) -> Vec<NodeRef<'t, 'g>> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(cur) = stack.pop() {
        if is_list_spine(cur.kind()) {
            let mut kids: Vec<_> = cur.children().collect();
            kids.reverse();
            stack.extend(kids);
        } else {
            out.push(cur);
        }
    }
    out
}

pub(crate) fn span_of(file: FileId, tree: &Tree<'_>, node: NodeRef<'_, '_>) -> Span {
    let range = node.byte_range();
    let start_pt = tree.point_for_byte(range.start);
    let end_pt = tree.point_for_byte(range.end);
    Span {
        file,
        start_byte: range.start as u32,
        end_byte: range.end as u32,
        start_line: (start_pt.row + 1) as u32,
        start_col: (start_pt.column + 1) as u32,
        end_line: (end_pt.row + 1) as u32,
        end_col: (end_pt.column + 1) as u32,
    }
}

pub(crate) fn split_callee(callee: &str) -> (Option<String>, String) {
    let trimmed = callee.trim();
    for sep in ["::", "->", "?.", "."] {
        if let Some(pos) = trimmed.rfind(sep) {
            let recv = trimmed[..pos].trim();
            let leaf = trimmed[pos + sep.len()..].trim();
            if !leaf.is_empty() {
                return (
                    (!recv.is_empty()).then(|| recv.to_string()),
                    leaf.to_string(),
                );
            }
        }
    }
    (None, trimmed.to_string())
}

pub(crate) fn unquote_string(raw: &str) -> String {
    let s = raw.trim();
    // Strip common string prefixes (b"", r"", f"", u"", r#""#).
    let s = s.trim_start_matches(['b', 'B', 'r', 'R', 'f', 'F', 'u', 'U']);
    if let Some(inner) = s
        .strip_prefix("\"\"\"")
        .and_then(|t| t.strip_suffix("\"\"\""))
    {
        return inner.to_string();
    }
    if let Some(inner) = s.strip_prefix("'''").and_then(|t| t.strip_suffix("'''")) {
        return inner.to_string();
    }
    if s.starts_with('#') {
        let hashes = s.bytes().take_while(|&b| b == b'#').count();
        let body = &s[hashes..];
        if let Some(inner) = body.strip_prefix('"')
            && inner.len() > hashes
            && inner[inner.len() - hashes..].bytes().all(|b| b == b'#')
            && inner.as_bytes()[inner.len() - hashes - 1] == b'"'
        {
            return inner[..inner.len() - hashes - 1].to_string();
        }
    }
    for q in ['"', '\'', '`'] {
        if let Some(inner) = s.strip_prefix(q).and_then(|t| t.strip_suffix(q)) {
            return inner.to_string();
        }
    }
    s.to_string()
}

pub(crate) fn is_string_kind(kind: &str) -> bool {
    matches!(
        kind,
        "string"
            | "raw_string"
            | "byte_string"
            | "bytes_string"
            | "string_literal"
            | "double_quoted_string"
            | "single_quoted_string"
            | "template_string"
            | "quoted_template"
            | "encoded_string"
            | "double_quoted_scalar"
            | "single_quoted_scalar"
            | "expr_string"
            | "raw_string_literal"
            | "multiline_string_literal"
            | "single_string"
            | "percent_string"
            | "json_string"
            | "char"
            | "char_literal"
    )
}

pub(crate) fn is_literal_kind(kind: &str) -> bool {
    is_string_kind(kind)
        || matches!(
            kind,
            "integer"
                | "int"
                | "float"
                | "number"
                | "number_literal"
                | "numeric_lit"
                | "expr_number"
                | "boolean"
                | "bool_lit"
                | "expr_boolean"
                | "null"
                | "null_lit"
                | "expr_null"
                | "true"
                | "false"
                | "keyword_true"
                | "keyword_false"
                | "nil"
                | "none"
                | "None"
                | "True"
                | "False"
        )
}

pub(crate) fn is_ident_kind(kind: &str) -> bool {
    matches!(
        kind,
        "identifier"
            | "ordinary_identifier"
            | "identifier_token"
            | "expr_identifier"
            | "variable_name"
            | "preprocessor_identifier"
            | "bare_key"
            | "dot_identifier"
            | "word_text"
    )
}

/// Collect distinct identifier leaf texts inside `node` (used for RHS def-use / argument taint).
pub(crate) fn collect_identifiers<'t, 'g>(
    ctx: &ExtractCtx<'t, 'g>,
    node: NodeRef<'t, 'g>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![node];
    while let Some(cur) = stack.pop() {
        let kind = cur.kind();
        if is_string_kind(kind) {
            continue;
        }
        if is_ident_kind(kind) {
            let text = ctx.text(cur).trim();
            if !text.is_empty() && !out.iter().any(|s| s == text) {
                out.push(text.to_string());
            }
            continue;
        }
        let mut kids: Vec<_> = cur.children().collect();
        kids.reverse();
        stack.extend(kids);
    }
    out
}

/// Checks if a CST expression node reduces down to a single literal value.
pub(crate) fn extract_literal<'t, 'g>(
    ctx: &ExtractCtx<'t, 'g>,
    mut node: NodeRef<'t, 'g>,
) -> Option<String> {
    for _ in 0..32 {
        let kind = node.kind();
        if is_literal_kind(kind) {
            return Some(if is_string_kind(kind) {
                unquote_string(ctx.text(node))
            } else {
                ctx.text(node).trim().to_string()
            });
        }
        let mut kids = node.children();
        let first = kids.next()?;
        if kids.next().is_some() {
            return None;
        }
        node = first;
    }
    None
}

/// Build an [`ArgExpr`] from a CST argument expression node.
pub(crate) fn make_arg<'t, 'g>(ctx: &ExtractCtx<'t, 'g>, node: NodeRef<'t, 'g>) -> ArgExpr {
    let literal_value = extract_literal(ctx, node);
    let is_literal = literal_value.is_some();
    let identifiers = if is_literal {
        Vec::new()
    } else {
        collect_identifiers(ctx, node)
    };
    ArgExpr {
        text: ctx.text(node).trim().to_string(),
        span: ctx.span(node),
        is_literal,
        literal_value,
        identifiers,
    }
}

/// Finds the first descendant matching `predicate` in depth-first pre-order.
pub(crate) fn find_first<'t, 'g>(
    node: NodeRef<'t, 'g>,
    predicate: impl Fn(NodeRef<'t, 'g>) -> bool,
) -> Option<NodeRef<'t, 'g>> {
    let mut stack = vec![node];
    while let Some(cur) = stack.pop() {
        if predicate(cur) {
            return Some(cur);
        }
        let mut kids: Vec<_> = cur.children().collect();
        kids.reverse();
        stack.extend(kids);
    }
    None
}

/// Finds the first direct child matching a kind.
pub(crate) fn child_of_kind<'t, 'g>(node: NodeRef<'t, 'g>, kind: &str) -> Option<NodeRef<'t, 'g>> {
    node.children().find(|c| c.kind() == kind)
}

/// Collects all direct or nested argument expressions inside an argument-list CST node.
pub(crate) fn collect_args_from_list<'t, 'g>(
    ctx: &ExtractCtx<'t, 'g>,
    arg_container: NodeRef<'t, 'g>,
    arg_item_kinds: &[&str],
) -> Vec<ArgExpr> {
    let mut args = Vec::new();
    let mut stack = vec![arg_container];
    while let Some(cur) = stack.pop() {
        let kind = cur.kind();
        if arg_item_kinds.contains(&kind) {
            let text = ctx.text(cur).trim();
            if !text.is_empty() && text != "," && text != "(" && text != ")" {
                args.push(make_arg(ctx, cur));
            }
            continue;
        }
        let mut kids: Vec<_> = cur.children().collect();
        kids.reverse();
        stack.extend(kids);
    }
    args
}
