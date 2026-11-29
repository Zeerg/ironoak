use ironoak::Tree;
use ironoak_abi::NONE;

pub fn assert_tree(tree: &Tree<'_>) {
    let nodes = tree.nodes();
    assert!(!nodes.is_empty());
    let root = tree.root();
    assert!(matches!(
        root.kind(),
        "document"
            | "source_file"
            | "config_file"
            | "module"
            | "program"
            | "translation_unit"
            | "compilation_unit"
    ));
    assert_eq!(root.byte_range(), 0..tree.source().len());
    assert!(root.parent().is_none());
    let mut visited = vec![false; nodes.len()];
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        assert!(
            !visited[node.id() as usize],
            "node cycle or duplicate child"
        );
        visited[node.id() as usize] = true;
        let range = node.byte_range();
        assert!(range.start <= range.end);
        assert!(range.end <= tree.source().len());
        let children: Vec<_> = node.children().collect();
        let mut previous_end = range.start;
        for (index, child) in children.iter().enumerate() {
            assert_eq!(child.parent().unwrap().id(), node.id());
            assert_eq!(node.child(index as u32).unwrap().id(), child.id());
            assert!(
                child.byte_range().start >= previous_end,
                "overlapping children in {}: child {} {:?}, previous end {}, source {:?}",
                node.kind(),
                child.kind(),
                child.byte_range(),
                previous_end,
                tree.source()
            );
            assert!(child.byte_range().end <= range.end);
            previous_end = child.byte_range().end;
        }
        assert!(node.child(children.len() as u32).is_none());
        assert_eq!(
            node.data().last_child,
            children.last().map_or(NONE, |n| n.id())
        );
        pending.extend(children);
    }
    assert!(visited.iter().all(|&seen| seen), "unreachable arena node");
}
