//! Kotlin and Swift CST -> Unified Semantic IR extractors (iterative, stack-safe).

use ironoak::NodeRef;

use super::{ExtractCtx, collect_identifiers, unquote_string};
use crate::model::{
    ArgExpr, BindingKind, ImportKind, ScopeKind, SymbolKind, SymbolModifiers, Visibility,
};

fn flatten_items<'t, 'g>(node: NodeRef<'t, 'g>) -> Vec<NodeRef<'t, 'g>> {
    let mut items = Vec::new();
    let mut stack = vec![node];
    while let Some(cur) = stack.pop() {
        match cur.kind() {
            "source_file" | "_items_opt" | "_items" | "_item" => {
                let mut kids: Vec<_> = cur.children().collect();
                kids.reverse();
                stack.extend(kids);
            }
            _ => items.push(cur),
        }
    }
    items
}

fn block_inner<'t, 'g>(node: NodeRef<'t, 'g>) -> Vec<NodeRef<'t, 'g>> {
    if let Some(opt) = node.children().find(|c| c.kind() == "_items_opt") {
        flatten_items(opt)
    } else {
        Vec::new()
    }
}

fn extract_interpolations<'t, 'g>(
    ctx: &mut ExtractCtx<'t, 'g>,
    node: NodeRef<'t, 'g>,
    is_swift: bool,
) {
    let mut walk = vec![node];
    while let Some(cur) = walk.pop() {
        if cur.kind() == "interpolation" {
            let inner = block_inner(cur);
            if is_swift {
                extract_swift_items(ctx, &inner);
            } else {
                extract_kotlin_items(ctx, &inner);
            }
            continue;
        }
        let mut kids: Vec<_> = cur.children().collect();
        kids.reverse();
        walk.extend(kids);
    }
}

// ============================================================================
// Kotlin
// ============================================================================

pub(crate) fn extract_kotlin<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, root: NodeRef<'t, 'g>) {
    let items = flatten_items(root);
    extract_kotlin_items(ctx, &items);
}

fn extract_kotlin_items<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, items: &[NodeRef<'t, 'g>]) {
    let mut i = 0;
    while i < items.len() {
        let node = items[i];
        match node.kind() {
            "import" => {
                let mut j = i + 1;
                let mut path = String::new();
                if j < items.len() && items[j].kind() == "identifier" {
                    path.push_str(ctx.text(items[j]).trim());
                    j += 1;
                    while j + 1 < items.len() && items[j].kind() == "." {
                        if items[j + 1].kind() == "identifier" {
                            path.push('.');
                            path.push_str(ctx.text(items[j + 1]).trim());
                            j += 2;
                        } else if items[j + 1].kind() == "operator"
                            && ctx.text(items[j + 1]).trim() == "*"
                        {
                            path.push_str(".*");
                            j += 2;
                            break;
                        } else {
                            break;
                        }
                    }
                }
                if !path.is_empty() {
                    ctx.emit_import(ImportKind::Import, path, Vec::new(), ctx.span(node));
                }
                i = j;
                continue;
            }
            "class" | "interface" | "object" => {
                let sym_kind = match node.kind() {
                    "interface" => SymbolKind::Interface,
                    "object" => SymbolKind::Module,
                    _ => SymbolKind::Class,
                };
                // Find the identifier name (skip anonymous `object : Foo` where `:` comes immediately)
                if i + 1 < items.len() && items[i + 1].kind() == "identifier" {
                    let name_node = items[i + 1];
                    let name = ctx.text(name_node).trim().trim_matches('`').to_string();
                    let sym_id = ctx.emit_symbol(
                        sym_kind,
                        name.clone(),
                        Visibility::Public,
                        SymbolModifiers::NONE,
                        ctx.span(node),
                        ctx.span(name_node),
                        Vec::new(),
                        None,
                        Vec::new(),
                    );
                    // Look ahead for the class/interface/object body `{ ... }` before next top-level keyword.
                    if let Some(body_idx) = find_decl_body(items, i + 2) {
                        ctx.push_symbol_context(sym_id, name);
                        ctx.push_scope(ScopeKind::Type, Some(sym_id), ctx.span(items[body_idx]));
                        let inner = block_inner(items[body_idx]);
                        extract_kotlin_items(ctx, &inner);
                        ctx.pop_scope();
                        ctx.pop_symbol_context();
                        i = body_idx + 1;
                        continue;
                    }
                }
            }
            "fun" => {
                // Skip optional `<T>` type parameters and optional `Receiver.` prefix to find function name
                let mut j = i + 1;
                if j < items.len()
                    && items[j].kind() == "operator"
                    && ctx.text(items[j]).trim() == "<"
                {
                    j = skip_angle_generics(items, j);
                }
                let mut fn_name_node = None;
                let mut paren_idx = None;
                let mut k = j;
                while k < items.len() && k < j + 16 {
                    if items[k].kind() == "parenthesized" {
                        paren_idx = Some(k);
                        break;
                    }
                    if items[k].kind() == "identifier" {
                        fn_name_node = Some(items[k]);
                    }
                    if matches!(
                        items[k].kind(),
                        "block" | "class" | "interface" | "object" | "fun"
                    ) {
                        break;
                    }
                    k += 1;
                }
                if let Some(name_node) = fn_name_node {
                    let name = ctx.text(name_node).trim().trim_matches('`').to_string();
                    let mut modifiers = SymbolModifiers::NONE;
                    if i > 0 && ctx.text(items[i - 1]).trim() == "suspend" {
                        modifiers.insert(SymbolModifiers::ASYNC);
                    }
                    let sym_kind = if ctx.current_symbol().is_some() {
                        SymbolKind::Method
                    } else {
                        SymbolKind::Function
                    };
                    let sym_id = ctx.emit_symbol(
                        sym_kind,
                        name.clone(),
                        Visibility::Public,
                        modifiers,
                        ctx.span(node),
                        ctx.span(name_node),
                        Vec::new(),
                        None,
                        Vec::new(),
                    );
                    if let Some(pidx) = paren_idx
                        && let Some(body_idx) = find_decl_body(items, pidx + 1)
                    {
                        ctx.push_symbol_context(sym_id, name);
                        ctx.push_scope(
                            ScopeKind::Function,
                            Some(sym_id),
                            ctx.span(items[body_idx]),
                        );
                        let inner = block_inner(items[body_idx]);
                        extract_kotlin_items(ctx, &inner);
                        ctx.pop_scope();
                        ctx.pop_symbol_context();
                        i = body_idx + 1;
                        continue;
                    }
                }
            }
            "typealias" => {
                if i + 1 < items.len() && items[i + 1].kind() == "identifier" {
                    let name_node = items[i + 1];
                    ctx.emit_symbol(
                        SymbolKind::TypeAlias,
                        ctx.text(name_node).trim().to_string(),
                        Visibility::Public,
                        SymbolModifiers::NONE,
                        ctx.span(node),
                        ctx.span(name_node),
                        Vec::new(),
                        None,
                        Vec::new(),
                    );
                }
            }
            "val" | "var" => {
                if i + 1 < items.len() && items[i + 1].kind() == "identifier" {
                    let name_node = items[i + 1];
                    let bkind = if node.kind() == "val" {
                        BindingKind::Const
                    } else {
                        BindingKind::Local
                    };
                    ctx.emit_binding(
                        ctx.text(name_node).trim().to_string(),
                        bkind,
                        String::new(),
                        Vec::new(),
                        None,
                        None,
                        ctx.span(node),
                    );
                }
            }
            "string_literal" | "raw_string_literal" => {
                ctx.emit_string(node);
                extract_interpolations(ctx, node, false);
            }
            "block" | "parenthesized" | "bracketed" => {
                let inner = block_inner(node);
                extract_kotlin_items(ctx, &inner);
            }
            "identifier" if i + 1 < items.len() && items[i + 1].kind() == "parenthesized" => {
                let text = ctx.text(node).trim();
                let arg_node = items[i + 1];
                let is_method = i >= 2 && items[i - 1].kind() == ".";
                let callee = if is_method {
                    format!("{}.{}", ctx.text(items[i - 2]).trim(), text)
                } else {
                    text.to_string()
                };
                let args = vec![ArgExpr {
                    text: ctx.text(arg_node).trim().to_string(),
                    span: ctx.span(arg_node),
                    is_literal: false,
                    literal_value: None,
                    identifiers: collect_identifiers(ctx, arg_node),
                }];
                ctx.emit_call(callee, args, ctx.span(node), is_method);
            }
            _ => {}
        }
        i += 1;
    }
}

// ============================================================================
// Swift
// ============================================================================

pub(crate) fn extract_swift<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, root: NodeRef<'t, 'g>) {
    let items = flatten_items(root);
    extract_swift_items(ctx, &items);
}

fn extract_swift_items<'t, 'g>(ctx: &mut ExtractCtx<'t, 'g>, items: &[NodeRef<'t, 'g>]) {
    let mut i = 0;
    while i < items.len() {
        let node = items[i];
        match node.kind() {
            "import" => {
                let mut j = i + 1;
                // Skip optional import kind (`import struct Foo.Bar`, `import func ...`)
                if j < items.len()
                    && matches!(
                        items[j].kind(),
                        "class"
                            | "struct"
                            | "enum"
                            | "protocol"
                            | "func"
                            | "var"
                            | "let"
                            | "typealias"
                    )
                {
                    j += 1;
                }
                let mut path = String::new();
                if j < items.len() && items[j].kind() == "identifier" {
                    path.push_str(ctx.text(items[j]).trim());
                    j += 1;
                    while j + 1 < items.len()
                        && items[j].kind() == "."
                        && items[j + 1].kind() == "identifier"
                    {
                        path.push('.');
                        path.push_str(ctx.text(items[j + 1]).trim());
                        j += 2;
                    }
                }
                if !path.is_empty() {
                    ctx.emit_import(ImportKind::Import, path, Vec::new(), ctx.span(node));
                }
                i = j;
                continue;
            }
            "class" | "struct" | "enum" | "actor" | "protocol" | "extension" => {
                let sym_kind = match node.kind() {
                    "struct" => SymbolKind::Struct,
                    "enum" => SymbolKind::Enum,
                    "protocol" => SymbolKind::Interface,
                    "extension" => SymbolKind::Module,
                    _ => SymbolKind::Class,
                };
                if i + 1 < items.len() && items[i + 1].kind() == "identifier" {
                    let name_node = items[i + 1];
                    let name = ctx.text(name_node).trim().trim_matches('`').to_string();
                    let attrs = if node.kind() == "actor" {
                        vec!["actor".into()]
                    } else {
                        Vec::new()
                    };
                    let sym_id = ctx.emit_symbol(
                        sym_kind,
                        name.clone(),
                        Visibility::Public,
                        SymbolModifiers::NONE,
                        ctx.span(node),
                        ctx.span(name_node),
                        Vec::new(),
                        None,
                        attrs,
                    );
                    if let Some(body_idx) = find_decl_body(items, i + 2) {
                        ctx.push_symbol_context(sym_id, name);
                        ctx.push_scope(ScopeKind::Type, Some(sym_id), ctx.span(items[body_idx]));
                        let inner = block_inner(items[body_idx]);
                        extract_swift_items(ctx, &inner);
                        ctx.pop_scope();
                        ctx.pop_symbol_context();
                        i = body_idx + 1;
                        continue;
                    }
                }
            }
            "func" | "init" => {
                let (name, name_span, search_start) = if node.kind() == "init" {
                    ("init".to_string(), ctx.span(node), i + 1)
                } else if i + 1 < items.len() && items[i + 1].kind() == "identifier" {
                    let name_node = items[i + 1];
                    (
                        ctx.text(name_node).trim().trim_matches('`').to_string(),
                        ctx.span(name_node),
                        i + 2,
                    )
                } else {
                    i += 1;
                    continue;
                };
                let mut modifiers = SymbolModifiers::NONE;
                // Check for `async` before `{`
                let body_idx = find_decl_body(items, search_start);
                let end_scan = body_idx.unwrap_or((search_start + 12).min(items.len()));
                if items[search_start..end_scan]
                    .iter()
                    .any(|n| n.kind() == "async")
                {
                    modifiers.insert(SymbolModifiers::ASYNC);
                }
                let sym_kind = if ctx.current_symbol().is_some() {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                };
                let sym_id = ctx.emit_symbol(
                    sym_kind,
                    name.clone(),
                    Visibility::Public,
                    modifiers,
                    ctx.span(node),
                    name_span,
                    Vec::new(),
                    None,
                    Vec::new(),
                );
                if let Some(bidx) = body_idx {
                    ctx.push_symbol_context(sym_id, name);
                    ctx.push_scope(ScopeKind::Function, Some(sym_id), ctx.span(items[bidx]));
                    let inner = block_inner(items[bidx]);
                    extract_swift_items(ctx, &inner);
                    ctx.pop_scope();
                    ctx.pop_symbol_context();
                    i = bidx + 1;
                    continue;
                }
            }
            "typealias" | "associatedtype" => {
                if i + 1 < items.len() && items[i + 1].kind() == "identifier" {
                    let name_node = items[i + 1];
                    ctx.emit_symbol(
                        SymbolKind::TypeAlias,
                        ctx.text(name_node).trim().to_string(),
                        Visibility::Public,
                        SymbolModifiers::NONE,
                        ctx.span(node),
                        ctx.span(name_node),
                        Vec::new(),
                        None,
                        Vec::new(),
                    );
                }
            }
            "let" | "var" => {
                if i + 1 < items.len() && items[i + 1].kind() == "identifier" {
                    let name_node = items[i + 1];
                    let bkind = if node.kind() == "let" {
                        BindingKind::Const
                    } else {
                        BindingKind::Local
                    };
                    let rhs_lit = if i + 3 < items.len()
                        && items[i + 2].kind() == "operator_token"
                        && ctx.text(items[i + 2]).trim() == "="
                        && matches!(
                            items[i + 3].kind(),
                            "string_literal" | "multiline_string_literal"
                        ) {
                        Some(unquote_string(ctx.text(items[i + 3])))
                    } else {
                        None
                    };
                    ctx.emit_binding(
                        ctx.text(name_node).trim().trim_matches('`').to_string(),
                        bkind,
                        String::new(),
                        Vec::new(),
                        rhs_lit,
                        None,
                        ctx.span(node),
                    );
                }
            }
            "string_literal" | "multiline_string_literal" => {
                ctx.emit_string(node);
                extract_interpolations(ctx, node, true);
            }
            "block" | "parenthesized" | "bracketed" => {
                let inner = block_inner(node);
                extract_swift_items(ctx, &inner);
            }
            "identifier" if i + 1 < items.len() && items[i + 1].kind() == "parenthesized" => {
                let text = ctx.text(node).trim();
                let arg_node = items[i + 1];
                let is_method = i >= 2 && items[i - 1].kind() == ".";
                let callee = if is_method {
                    format!("{}.{}", ctx.text(items[i - 2]).trim(), text)
                } else {
                    text.to_string()
                };
                let args = vec![ArgExpr {
                    text: ctx.text(arg_node).trim().to_string(),
                    span: ctx.span(arg_node),
                    is_literal: false,
                    literal_value: None,
                    identifiers: collect_identifiers(ctx, arg_node),
                }];
                ctx.emit_call(callee, args, ctx.span(node), is_method);
            }
            _ => {}
        }
        i += 1;
    }
}

fn skip_angle_generics(items: &[NodeRef<'_, '_>], start: usize) -> usize {
    let mut depth = 0usize;
    let mut j = start;
    while j < items.len() {
        let t = items[j].kind();
        if t == "operator" || t == "operator_token" {
            // Stop quickly if angle brackets aren't balanced
            depth = depth.saturating_add(1);
            if depth > 64 {
                return start;
            }
        }
        // Heuristic: stop right after `>`
        if let Ok(s) = std::str::from_utf8(items[j].text()) {
            let trimmed = s.trim();
            if trimmed == ">" || trimmed == ">>" {
                return j + 1;
            }
        }
        if matches!(items[j].kind(), "block" | "parenthesized" | ";") {
            return j;
        }
        j += 1;
    }
    start
}

fn find_decl_body(items: &[NodeRef<'_, '_>], start: usize) -> Option<usize> {
    let limit = (start + 32).min(items.len());
    for (offset, item) in items[start..limit].iter().enumerate() {
        match item.kind() {
            "block" => return Some(start + offset),
            ";" | "class" | "interface" | "object" | "struct" | "enum" | "actor" | "protocol"
            | "extension" | "fun" | "func" | "val" | "var" | "let" | "typealias" | "import" => {
                return None;
            }
            "operator" | "operator_token"
                if std::str::from_utf8(item.text()).is_ok_and(|s| s.trim() == "=") =>
            {
                return None;
            }
            _ => {}
        }
    }
    None
}
