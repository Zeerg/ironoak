use ironoak::{Edit, Language, Parser};
use std::io::Write;
use std::process::{Command, Stdio};

mod common;
use common::assert_tree;

fn node_spans(tree: &ironoak::Tree<'_>, kind: &str) -> Vec<(String, std::ops::Range<usize>)> {
    let mut found = Vec::new();
    let mut cursor = tree.root().walk();
    loop {
        let node = cursor.node();
        if node.kind() == kind {
            let range = node.byte_range();
            found.push((tree.source()[range.clone()].to_owned(), range));
        }
        if cursor.goto_first_child() || cursor.goto_next_sibling() {
            continue;
        }
        while cursor.goto_parent() {
            if cursor.goto_next_sibling() {
                break;
            }
        }
        if cursor.depth() == 0 {
            break;
        }
    }
    found
}

#[test]
fn html_structural_positive_probes_and_generated_combinations() {
    let mut samples = vec![
        "",
        "text",
        " hello world ",
        "\n  line\n",
        "&amp; &#169; &#x1f600;",
        "<!--x-->",
        "<!-- a -- b -->",
        "<!DOCTYPE html>",
        "<!doctype html>",
        "<!DoCtYpE html>",
        "<p></p>",
        "<P class='x'></P>",
        "<custom-widget></custom-widget>",
        "<x-tag data_id:value=ok></x-tag>",
        "<img>",
        "<br/>",
        "<input disabled>",
        "<meta charset=utf-8>",
        "<a href=https://example.test>x</a>",
        "<a title=hello&amp;world>text</a>",
        "<div id=one class=two></div>",
        "<div title=\"quoted\" data-x='single'></div>",
        "<hr>",
        "<source src=x>",
        "<wbr>",
        "<p>one <b>two</b> three</p>",
        "<div><!--c-->text</div>",
        "<section><article><p>x</p></article></section>",
        "<svg><path></path></svg>",
        "<x-thing a b=c d='e'></x-thing>",
        "<button disabled selected></button>",
        "<input type=text value=abc disabled>",
        "<div title='a b'></div>",
        "<p>two words</p>",
        "<p>line\nbreak</p>",
        "before<br>after",
        "<pre>  keep  </pre>",
        "<script>if (a < b) { x = '<tag>'; }</script>",
        "<style>.x { color: red }</style>",
        "<script>const s = '</scriptx>';\n</script>",
        "<div></span>",
        "<div class=foo/bar></div>",
        "<div id=a id=b></div>",
        "<style>.x { color: red }</style>",
        "<div><span>nested</span></div>",
        "<custom-box aria-label=ok></custom-box>",
        "<script type=text>left < right && value > zero;</script>",
        "<script>const template = `html <i> raw`;</script>",
        "<style>.a::before { content: '<'; }</style>",
        "<SCRIPT>const x = 1;</SCRIPT>",
        "<STYLE>.x { color: blue }</STYLE>",
        "<div><p></div>",
        "<ul><li>One<li>Two</ul>",
        "<table><tr><th>One<th>Two<tr><td>Three<td>Four</table>",
        "<dl><dt>Coffee<dd>Black hot drink</dl>",
        "<ruby>東<rb>京<rt>とう<rt>きょう</ruby>",
        "<!doctype html><html><head>",
        "<p>&copy; {{< year >}}</p>",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    for tag in [
        "div",
        "span",
        "p",
        "section",
        "article",
        "main",
        "aside",
        "custom-box",
    ] {
        samples.push(format!("<{tag} data-k=v> text </{tag}>"));
    }
    for tag in ["img", "input", "br", "hr", "meta", "link", "area", "wbr"] {
        samples.push(format!("<{tag} disabled data-id=abc>"));
    }
    let mut parser = Parser::new(Language::html());
    for source in samples {
        let tree = parser.parse(&source).unwrap();
        assert!(
            !tree.root().has_error(),
            "{}: {:?}",
            source,
            tree.errors().map(|n| n.byte_range()).collect::<Vec<_>>()
        );
        assert_tree(&tree);
    }
}

#[test]
fn html_named_nodes_preserve_exact_text_and_attribute_spans() {
    let source = "  <x-card data-id=abc disabled title='hello world'> text &amp; </x-card>\n";
    let tree = Parser::new(Language::html()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_tree(&tree);
    for kind in ["text", "tag_name", "attribute_name", "attribute_value"] {
        assert!(
            !node_spans(&tree, kind).is_empty(),
            "missing {kind}: {}",
            tree.sexp()
        );
    }
    let texts = node_spans(&tree, "text");
    assert!(texts.iter().any(|(text, _)| text == "  "));
    assert!(texts.iter().any(|(text, _)| text == " text &amp; "));
    let vals = node_spans(&tree, "attribute_value");
    for text in ["abc", "'hello world'"] {
        let start = source.find(text).unwrap();
        assert!(vals.contains(&(text.to_owned(), start..start + text.len())));
    }
    for (kind, text) in [("tag_name", "x-card"), ("attribute_name", "data-id")] {
        let spans = node_spans(&tree, kind);
        let start = source.find(text).unwrap();
        assert!(spans.contains(&(text.to_owned(), start..start + text.len())));
    }
    let text = " text &amp; ";
    let start = source.find(text).unwrap();
    assert!(texts.contains(&(text.to_owned(), start..start + text.len())));
    assert!(node_spans(&tree, "raw_text").is_empty());
}

#[test]
fn html_raw_text_nodes_keep_script_and_style_bytes() {
    for (source, expected) in [
        ("<script>if (a < b) {}</script >", "if (a < b) {}"),
        (
            "<style>.a { content: '<'; }</STYLE\n>",
            ".a { content: '<'; }",
        ),
    ] {
        let tree = Parser::new(Language::html()).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}", tree.sexp());
        assert_eq!(node_spans(&tree, "raw_text")[0].0, expected);
        assert_tree(&tree);
    }
}

#[test]
fn html_upstream_unicode_attributes_and_void_closing_tag_keep_structure() {
    let source = "<input value=yes class=\"a\" data-\u{1f4a9}></input>\n";
    assert_eq!(source.len(), 46);
    let mut parser = Parser::new(Language::html());
    let tree = parser.parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_tree(&tree);
    for (kind, text) in [
        ("attribute_name", "data-\u{1f4a9}"),
        ("attribute_value", "yes"),
        ("attribute_value", "\"a\""),
        ("erroneous_end_tag", "</input>"),
    ] {
        let start = source.find(text).unwrap();
        assert!(node_spans(&tree, kind).contains(&(text.into(), start..start + text.len())));
    }
    assert_eq!(node_spans(&tree, "attribute").len(), 3);
    assert_eq!(node_spans(&tree, "void_element").len(), 1);

    let image = ironoak::PrecompiledGrammar::from_bytes(&Language::html().to_bytes()).unwrap();
    let loaded = Parser::new(image.language()).parse(source).unwrap();
    assert_eq!(tree.nodes(), loaded.nodes());

    let start = source.find("yes").unwrap();
    let changed = source.replacen("yes", "no", 1);
    let incremental = parser
        .reparse(
            &changed,
            Edit {
                start_byte: start as u32,
                old_end_byte: (start + 3) as u32,
                new_end_byte: (start + 2) as u32,
            },
        )
        .unwrap();
    let fresh = Parser::new(Language::html()).parse(&changed).unwrap();
    assert!(!incremental.root().has_error(), "{}", incremental.sexp());
    assert_eq!(incremental.nodes(), fresh.nodes());
    assert_tree(&incremental);
}

#[test]
fn html_attribute_value_modes_restore_script_and_style_headers() {
    for source in [
        "<script type='text/javascript' data-\u{1f4a9}=yes>if (a < b) {}</script>",
        "<style type=text/css data-\u{1f4a9}>.x { color: red }</style>",
        "<div @click=run data-x='hello world' disabled></div><br></br>",
    ] {
        let tree = Parser::new(Language::html()).parse(source).unwrap();
        assert!(!tree.root().has_error(), "{}: {}", source, tree.sexp());
        assert_tree(&tree);
    }
    for source in [
        "<div \"bad\"></div>",
        "<div 'bad'></div>",
        "<input value=></input>",
        "<script type='unterminated>body</script>",
    ] {
        let tree = Parser::new(Language::html()).parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "accepted {source}: {}",
            tree.sexp()
        );
        assert_tree(&tree);
    }
}

#[test]
fn html_tokens_and_spans_match_python_html_parser_reference() {
    let source = " \n<div id=box title='a &amp; b'>\n  hello &amp;\n <script>if (a < b) {}</script >\n <style>.x { content: '<'; }</STYLE\n></div>\n";
    let reference = r#"import sys
from html.parser import HTMLParser
class P(HTMLParser):
 def __init__(self): super().__init__(convert_charrefs=False); self.events=[]
 def handle_starttag(self, tag, attrs): self.events.append(('start', tag, attrs))
 def handle_endtag(self, tag): self.events.append(('end', tag))
 def handle_data(self, data): self.events.append(('data', data))
 def handle_entityref(self, name): self.events.append(('entity', name))
p=P(); p.feed(sys.stdin.read())
assert ('start', 'div', [('id', 'box'), ('title', 'a & b')]) in p.events
assert ('data', ' \n') in p.events
assert ('data', '\n  hello ') in p.events
assert ('entity', 'amp') in p.events
assert ('data', 'if (a < b) {}') in p.events
assert ('data', ".x { content: '<'; }") in p.events
assert ('end', 'div') in p.events
"#;
    let mut child = Command::new("python3")
        .args(["-c", reference])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("python3 required as a token reference");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = Parser::new(Language::html()).parse(source).unwrap();
    assert!(!tree.root().has_error(), "{}", tree.sexp());
    assert_tree(&tree);
    let attr = "'a &amp; b'";
    let start = source.find(attr).unwrap();
    assert!(
        node_spans(&tree, "attribute_value").contains(&(attr.into(), start..start + attr.len()))
    );
    for text in [" \n", "\n  hello &amp;\n "] {
        let start = source.find(text).unwrap();
        assert!(node_spans(&tree, "text").contains(&(text.into(), start..start + text.len())));
    }
    let raw = node_spans(&tree, "raw_text");
    for body in ["if (a < b) {}", ".x { content: '<'; }"] {
        assert!(raw.iter().any(|(text, _)| text == body));
    }
}

#[test]
fn html_malformed_or_unsupported_strict_structure_is_reported() {
    // These are structural-subset failures, not claims that HTML5 parsers reject them.
    for source in [
        "<div>",
        "</div>",
        "<div><span></div>",
        "<div><b></div>",
        "<a href=></a>",
        "<a title=\"open></a>",
        "<div attr=one two=></div>",
        "<",
        "</",
        "<!DOCTYPE>",
        "<!-- open",
        "<p><b>x</p>",
        "<x-tag a=\"x></x-tag>",
        "<div =x></div>",
        "<a href></a",
        "<div a=></div>",
        "<custom-tag a='unterminated></custom-tag>",
        "<script>unterminated",
    ] {
        let tree = Parser::new(Language::html()).parse(source).unwrap();
        assert!(
            tree.root().has_error(),
            "unexpectedly clean strict parse: {source:?}"
        );
        assert_tree(&tree);
    }
}

#[test]
fn html_mode_aware_edits_match_fresh_node_arrays() {
    let source = "<div title=old>hello <b>world</b></div>";
    let mut parser = Parser::new(Language::html());
    let edits = [
        (11, 14, "new"),
        (16, 21, "goodbye"),
        (0, 0, "<!--x-->"),
        (source.len(), source.len(), " "),
    ];
    for (start, end, replacement) in edits {
        parser.parse(source).unwrap();
        let changed = format!("{}{}{}", &source[..start], replacement, &source[end..]);
        let incremental = parser
            .reparse(
                &changed,
                Edit {
                    start_byte: start as u32,
                    old_end_byte: end as u32,
                    new_end_byte: (start + replacement.len()) as u32,
                },
            )
            .unwrap();
        let fresh = Parser::new(Language::html()).parse(&changed).unwrap();
        assert_eq!(incremental.nodes(), fresh.nodes(), "{changed}");
        assert_tree(&incremental);
    }
}
