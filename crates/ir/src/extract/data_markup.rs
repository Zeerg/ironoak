//! SQL, HCL, TOML, JSON, and HTML CST -> Unified Semantic IR extractors (iterative, stack-safe).

use ironoak::NodeRef;

use super::{
    ExtractCtx, collect_args_from_list, collect_identifiers, extract_literal, find_first,
    flatten_spine, is_list_spine, is_string_kind, unquote_string,
};
use crate::model::{BindingKind, ScopeKind, SymbolKind, SymbolModifiers, Visibility};

// ============================================================================
// SQL (iterative)
// ============================================================================

pub(crate) fn extract_sql<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, root: NodeRef<'t, 'g>) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let kind = node.kind();
        if is_string_kind(kind) {
            ctx.emit_string(node);
            continue;
        }
        match kind {
            "create_table_statement" | "create_view_statement" | "create_index_statement" => {
                if let Some(id) = find_first(node, |n| n.kind() == "identifier") {
                    let sym_kind = if kind == "create_table_statement" {
                        SymbolKind::Struct
                    } else {
                        SymbolKind::Block
                    };
                    ctx.emit_symbol(
                        sym_kind,
                        ctx.text(id).trim().to_string(),
                        Visibility::Public,
                        SymbolModifiers::EXPORTED,
                        ctx.span(node),
                        ctx.span(id),
                        Vec::new(),
                        None,
                        vec![kind.to_string()],
                    );
                }
            }
            "function_call" => {
                if let Some(id) = find_first(node, |n| n.kind() == "identifier") {
                    let callee = ctx.text(id).trim().to_string();
                    let args = collect_args_from_list(ctx, node, &["expression"]);
                    ctx.emit_call(callee, args, ctx.span(node), false);
                }
                continue;
            }
            _ => {}
        }
        let mut kids: Vec<_> = node.children().collect();
        kids.reverse();
        stack.extend(kids);
    }
}

// ============================================================================
// HCL (Terraform / Packer / Nomad / Vault)
// ============================================================================

pub(crate) fn extract_hcl<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, node: NodeRef<'t, 'g>) {
    let kind = node.kind();
    if is_string_kind(kind) {
        ctx.emit_string(node);
        return;
    }
    if is_list_spine(kind) {
        for child in flatten_spine(node) {
            extract_hcl(ctx, child);
        }
        return;
    }
    match kind {
        "block" => {
            let mut labels = Vec::new();
            let mut first_span = ctx.span(node);
            for child in node.children() {
                if child.kind() == "identifier" && labels.is_empty() {
                    labels.push(ctx.text(child).trim().to_string());
                    first_span = ctx.span(child);
                } else if child.kind() == "block_label" {
                    labels.push(unquote_string(ctx.text(child)));
                }
            }
            let block_type = labels.first().cloned().unwrap_or_else(|| "block".into());
            let name = if labels.len() > 1 {
                labels[1..].join(".")
            } else {
                block_type.clone()
            };
            let sym_id = ctx.emit_symbol(
                SymbolKind::Block,
                name.clone(),
                Visibility::Public,
                SymbolModifiers::NONE,
                ctx.span(node),
                first_span,
                Vec::new(),
                None,
                vec![block_type],
            );
            ctx.push_symbol_context(sym_id, name);
            ctx.push_scope(ScopeKind::Block, Some(sym_id), ctx.span(node));
            for child in node.children() {
                if child.kind() == "body" {
                    extract_hcl(ctx, child);
                }
            }
            ctx.pop_scope();
            ctx.pop_symbol_context();
            return;
        }
        "attribute" => {
            let kids: Vec<_> = node.children().collect();
            if kids.len() >= 3 {
                let lhs = kids[0];
                let rhs = kids[2];
                extract_hcl(ctx, rhs);
                ctx.emit_binding(
                    ctx.text(lhs).trim().to_string(),
                    BindingKind::Assign,
                    ctx.text(rhs).trim().to_string(),
                    collect_identifiers(ctx, rhs),
                    extract_literal(ctx, rhs),
                    ctx.last_call_in(rhs),
                    ctx.span(node),
                );
                return;
            }
        }
        "function_call" => {
            let kids: Vec<_> = node.children().collect();
            if let Some(&first) = kids.first() {
                let callee = ctx.text(first).trim().to_string();
                let args = collect_args_from_list(ctx, node, &["expression"]);
                ctx.emit_call(callee, args, ctx.span(node), false);
            }
            return;
        }
        _ => {}
    }
    for child in node.children() {
        extract_hcl(ctx, child);
    }
}

// ============================================================================
// TOML (iterative)
// ============================================================================

pub(crate) fn extract_toml<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, root: NodeRef<'t, 'g>) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let kind = node.kind();
        if is_string_kind(kind) {
            ctx.emit_string(node);
            continue;
        }
        match kind {
            "table" | "array_of_tables" => {
                if let Some(k) = find_first(node, |n| n.kind() == "key") {
                    let name = ctx.text(k).trim().to_string();
                    ctx.emit_symbol(
                        SymbolKind::Block,
                        name,
                        Visibility::Public,
                        SymbolModifiers::NONE,
                        ctx.span(node),
                        ctx.span(k),
                        Vec::new(),
                        None,
                        vec![kind.to_string()],
                    );
                }
            }
            "pair" => {
                let kids: Vec<_> = node.children().collect();
                if kids.len() >= 3 {
                    let k = kids[0];
                    let v = kids[2];
                    ctx.emit_binding(
                        ctx.text(k).trim().to_string(),
                        BindingKind::Const,
                        ctx.text(v).trim().to_string(),
                        Vec::new(),
                        extract_literal(ctx, v),
                        None,
                        ctx.span(node),
                    );
                    stack.push(v);
                    continue;
                }
            }
            _ => {}
        }
        let mut kids: Vec<_> = node.children().collect();
        kids.reverse();
        stack.extend(kids);
    }
}

// ============================================================================
// JSON (iterative)
// ============================================================================

pub(crate) fn extract_json<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, root: NodeRef<'t, 'g>) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let kind = node.kind();
        if is_string_kind(kind) {
            ctx.emit_string(node);
            continue;
        }
        if kind == "pair" {
            let kids: Vec<_> = node.children().collect();
            if kids.len() >= 3 {
                let k = unquote_string(ctx.text(kids[0]));
                let v = kids[2];
                ctx.emit_binding(
                    k,
                    BindingKind::Const,
                    ctx.text(v).trim().to_string(),
                    Vec::new(),
                    extract_literal(ctx, v),
                    None,
                    ctx.span(node),
                );
                stack.push(v);
                continue;
            }
        }
        let mut kids: Vec<_> = node.children().collect();
        kids.reverse();
        stack.extend(kids);
    }
}

// ============================================================================
// HTML (iterative)
// ============================================================================

pub(crate) fn extract_html<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, root: NodeRef<'t, 'g>) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let kind = node.kind();
        if matches!(kind, "quoted_attribute_value" | "attribute_value") {
            ctx.emit_string(node);
            continue;
        }
        if kind == "attribute" {
            let kids: Vec<_> = node.children().collect();
            if kids.len() >= 3 {
                let k = ctx.text(kids[0]).trim().to_string();
                let v = kids[2];
                ctx.emit_binding(
                    k,
                    BindingKind::Assign,
                    ctx.text(v).trim().to_string(),
                    Vec::new(),
                    Some(unquote_string(ctx.text(v))),
                    None,
                    ctx.span(node),
                );
                stack.push(v);
                continue;
            }
        }
        let mut kids: Vec<_> = node.children().collect();
        kids.reverse();
        stack.extend(kids);
    }
}
