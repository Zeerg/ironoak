# HTML grammar scope

This grammar parses a strict structural subset of HTML. It covers ordinary
start and end tags, void tags, self-closing tags, attributes, comments,
doctypes, and text. Attribute values may be quoted or unquoted. Text includes
spaces and newlines. Do not treat its errors as HTML5 conformance errors.

HTML5 parsers recover from many unmatched tags and omitted end tags. This
grammar requires an explicit end tag at each non-void nesting level. It does
not verify that the end-tag name matches the start-tag name. It also does not
implement tree-construction rules or implied elements.

Script and style bodies use raw-text lexer modes. Their closing boundary is
case-insensitive `</script>` or `</style>`, with optional HTML whitespace
before `>`. The lexer does not allow whitespace between `</` and the tag
name. HTML5's escaping states are not modeled. Character
references remain source text; entities are not decoded.
