#[doc = r#"raw " docs"#]
fn raw_literals() { let zero = r""; let one = r#"a"b"#; let two = r##"a "# b"##; let three = r###"a "## b"###; let tail = r##""#"##; let plain = "old\n"; }
fn raw_bytes() { let zero = br""; let one = br#"a"b"#; let two = br##"a "# b"##; let three = br###"a "## b"###; let plain = b"old\n"; }
fn suffixes() { let text = r#"café"#suffix_12; let bytes = br##"value"##_name; let index = r""_1; let keyword = br""if; }
fn literal_patterns(value: Value) { match value { r#"raw"# => (), br##"bytes"## => (), Some(r###"nested"###) => (), _ => () } }
tokens! { r"" r#"a"b"# br##"a "# b"## r###"a "## b"### }
fn empty() { ;;; }
fn after_if() { if true {};; 2 }
fn after_while() { while false {};; }
fn after_loop() { loop { break; }; }
fn after_for() { for item in items {};; }
fn after_block() { { 1 };; }
fn after_macro() { m!{};; }
fn inner() { #![allow(unused)] ;; }
fn match_boundary(value: Value) { match value { _ => value }; ; fn local() {} match value { _ => value } fn next() {} ; }
fn attributed_match_boundary(value: Value) { #[allow(unused)] match value { _ => value }; ; fn local() {} #[allow(unused)] match value { _ => value } fn next() {} ; }
