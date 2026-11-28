//! Prints complete legacy parser arrays for runtime compatibility checks.

use ironoak as _;
use ironoak_abi as abi;

fn main() {
    for (name, grammar, source) in [
        (
            "rust",
            ironoak_rust::grammar(),
            include_str!("../../../grammars/rust/corpus/framework.rs"),
        ),
        (
            "bash",
            &ironoak_bash::mode_grammar().common,
            include_str!("../../../grammars/bash/corpus/framework.bash"),
        ),
        (
            "php",
            &ironoak_php::mode_grammar().common,
            include_str!("../../../grammars/php/corpus/framework.php"),
        ),
        (
            "typescript",
            &ironoak_typescript::mode_grammar().common,
            include_str!("../../../grammars/typescript/corpus/framework.ts"),
        ),
        (
            "python",
            &ironoak_python::mode_grammar().common,
            "def inspect(value: int = 1):\n    return f\"result {value + 1!r}\"\n",
        ),
        (
            "go",
            &ironoak_go::mode_grammar().common,
            "package main\nfunc main() { value := 1; { value = value + 1 }; print(value) }\n",
        ),
        (
            "json",
            ironoak_json::grammar(),
            "{\"name\": [1, true, null], \"object\": {\"empty\": {}}}",
        ),
        (
            "sql",
            ironoak_sql::grammar(),
            "CREATE TABLE items (id INTEGER PRIMARY KEY, value TEXT); SELECT value FROM items WHERE id = 1;",
        ),
        (
            "html",
            &ironoak_html::mode_grammar().common,
            "<!DOCTYPE html><html><body><p class=\"text\">value</p></body></html>",
        ),
        (
            "toml",
            &ironoak_toml::mode_grammar().common,
            "[tool]\nvalue = [1, 2, 3]\nmessage = \"text\"\n",
        ),
    ] {
        let mut nodes = vec![abi::Node::default(); 262_144];
        let mut stack = vec![abi::StackEntry::default(); 65_536];
        let mut tokens = vec![abi::Token::default(); 262_144];
        let mut input = source.to_owned();
        let mut context = abi::Context {
            grammar,
            source: input.as_ptr(),
            source_len: input.len() as u64,
            nodes: nodes.as_mut_ptr(),
            node_capacity: nodes.len() as u32,
            node_count: 0,
            stack: stack.as_mut_ptr(),
            stack_capacity: stack.len() as u32,
            stack_len: 0,
            tokens: tokens.as_mut_ptr(),
            token_capacity: tokens.len() as u32,
            token_count: 0,
            root: abi::NONE,
            error_count: 0,
            status: 0,
            lexed_bytes: 0,
            reused_tokens: 0,
            last_error_byte: abi::NONE,
        };
        for phase in ["fresh", "edited", "malformed"] {
            if phase != "fresh" {
                let end = input.len() as u32;
                let suffix = if phase == "edited" { "\n" } else { " @" };
                let edit = abi::Edit {
                    start_byte: end,
                    old_end_byte: end,
                    new_end_byte: end + suffix.len() as u32,
                };
                // Invalidation reads offsets only. The previous source is still valid.
                assert_eq!(
                    unsafe { abi::ironoak_invalidate(&mut context, &edit) },
                    abi::OK
                );
                input.push_str(suffix);
                context.source = input.as_ptr();
                context.source_len = input.len() as u64;
            }
            // The descriptor owns the tables. All initialized buffers are disjoint.
            let status = unsafe {
                if grammar.abi_version == abi::MODE_ABI_VERSION {
                    abi::ironoak_parse_modes(&mut context)
                } else {
                    abi::ironoak_parse(&mut context)
                }
            };
            assert_eq!(status, abi::OK, "{name}/{phase}");
            if phase == "fresh" {
                assert_eq!(context.error_count, 0, "{name}");
            }
            println!("{name}/{phase}");
            println!(
                "metadata {:?}",
                [
                    context.node_count,
                    context.stack_len,
                    context.token_count,
                    context.root,
                    context.error_count,
                    context.status,
                    context.lexed_bytes,
                    context.reused_tokens,
                    context.last_error_byte,
                ]
            );
            println!("nodes {:?}", &nodes[..context.node_count as usize]);
            println!("stack {:?}", &stack[..context.stack_len as usize]);
            println!("tokens {:?}", &tokens[..context.token_count as usize]);
        }
    }
}
