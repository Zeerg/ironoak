# Rust grammar subset

This grammar builds named AST nodes for a small Rust subset.
It supports functions, parameters, return types, and local `let` bindings.
It supports named structs, tuple structs, unit enum variants, and enum variants with tuple or named payloads. It supports impl blocks and basic items.
It supports blocks, if/else, while, for/in, loop, and control statements.
Blocks support `use`, struct declarations, and plain or generic function declarations.
Function and method bodies accept leading inner attributes through named `function_inner_block` nodes.
Their nonempty `function_inner_attributes` nodes retain each named `function_inner_attribute` counterpart, including repeated attributes.
Function body attributes require the adjacent `#!` prefix, retained as one `inner_attribute_start` punctuation token.
Spaces or comments between `#` and `!` are valid Rust syntax but remain unsupported in function body attributes.
Existing crate and module attributes keep their `inner_attribute` nodes and accept adjacent or separated prefixes.
These bodies retain the complete statement list, block tail, and delimiter tokens.
Plain, generic, async, where-clause, local, trait-default, and supported const functions use parallel body routes.
Functions without inner attributes keep their original `block` nodes and productions.
Other block contexts still use the existing `block` rules without inner attributes.
Leading inner attributes in closures, async blocks, loops, match arms, and block initializers are valid Rust syntax but remain unsupported.
Inner attributes after a statement or directly inside an if/else branch are invalid Rust syntax.
Bare blocks and outer-attributed blocks can appear as statements without a semicolon.
They retain complete `statement`, `block`, and existing continuation nodes.
They can precede local bindings, control blocks, scalar tails, parenthesized expressions, or arrays.
A following parenthesized expression or array starts a separate statement, not a block call or index.
Blocks cannot start binary or cast expressions in statement position.
Bare and repeated semicolons use named `empty_statement` nodes inside the complete `statement` and block wrappers.
They also work after control blocks, standalone blocks, macro statements, and leading function-body inner attributes.
Outer attributes cannot apply to empty statements. Block postfix operations remain unsupported.
Bare match statements retain their first semicolon. Additional semicolons use `empty_statement` nodes.
Semiless matches use parallel `bare_match_continuation` and `nonempty_statement` wrappers before an ordinary continuation.
Blocks support valued `return` and `break` tails without semicolons.
These tails retain `block_tail` and use named `block_tail_return_expression` or `block_tail_break_expression` nodes.
Valued `break` statements also accept a semicolon. Existing return and break statement routes remain unchanged.
Bare `return` and `break` tails remain unsupported. These control expressions are not general expression operands.
Local struct declarations accept outer attributes.
Block functions omit visibility. They accept outer attributes and leading inner body attributes.
Generic block functions support async and where clauses.
A no-else `if` block can precede a scalar tail expression.
A `while` or `for` block can stand alone or precede that tail.
Control blocks can precede more statements or control blocks.
Bare match expressions can end a block or precede more statements, matches, and control blocks without a semicolon.
Match statements also accept semicolons and outer attributes.
Named statement and bare-match expression families retain their existing wrappers and add three named bitwise layers.
All four expression families also retain a named cast layer between unary and multiplicative expressions.
At statement start, a match can continue with fields, methods, `.await`, or `?`, then ordinary postfix operations.
These suffixed expressions need a semicolon before another statement.
A following parenthesized expression or array starts a separate expression, not a bare-match call or index.
Bare matches cannot start binary expressions in statement position. Initializers, arguments, closure bodies, grouped expressions, and operator operands keep ordinary expressions.
Brace macro statements reuse these bare-match wrappers and semicolon rules through complete `brace_macro_token_group` counterparts.
Parenthesized and bracketed statement macros retain `nonbrace_macro_token_group` counterparts and require semicolons before another statement.
Ordinary and condition macro expressions retain their existing `macro_token_group` nodes.
An if/else expression can be a block tail.
Control blocks cannot be binary operands in this subset.
Character literals contain one ASCII byte or one simple escape.
It supports paths, calls, fields, indexing, references, unary operators, and binary operators.
Call arguments also accept bare blocks through named `block_argument` nodes.
Blocks can appear first, between expressions, or last, with an optional trailing comma.
Method calls and qualified calls reuse the same argument list.
Nonempty array literals reuse this list and also accept block elements with the same node.
These routes retain each complete `block`, its statements, its tail, and existing expression wrappers inside it.
They do not add general block expressions, grouped blocks, block operands, block postfix operations, or block return values.
Binary operators use separate precedence levels.
Casts use `as` and a named `cast_type` containing an existing type path, including `_`.
Pointer, reference, tuple, array, and function-pointer cast targets remain unsupported.
Unary expressions bind before casts. Casts bind before multiplication and associate from left to right.
Named `_trailing_cast` counterparts retain each precedence level when its rightmost operand is an ungrouped cast.
Other expressions keep the original precedence nodes, including expressions with a cast before another arithmetic operand.
An ungrouped trailing cast cannot precede comparison `<`. Parentheses permit `(index as u64) < end`.
Statement casts use the same left-edge restrictions as other statement expressions.
Bare matches retain a cast wrapper but cannot continue directly with `as` in statement position.
Parentheses or an existing match suffix permit a statement cast.
The grammar uses canonical LR tables.
Local limits are 16,384 states and 8,000,000 LR items. The shared compiler limits remain unchanged.
Bitwise precedence is additive, then `&`, then `^`, then `|`, then comparison, from highest to lowest.
Normal, condition, and statement expressions support `&=`, `^=`, and `|=` assignments.
Ranges support `start..end`, `start..=end`, and `start..` in ordinary and condition expressions.
Range endpoints use the existing additive-expression subset. Inclusive ranges still require an upper endpoint.
Half-open ranges also support `..end` with named prefix-range nodes in all three expression contexts.
Prefix inclusive ranges remain unsupported.
Tuple expressions support one or more elements and an optional trailing comma.
Function pointer types and callable trait bounds support unnamed parameter types and an optional return type.
Higher-ranked trait bounds accept one lifetime and a callable or ordinary trait path.
These bounds can also follow `+`. Multiple bound lifetimes remain unsupported.
Dynamic trait object types retain `dyn` and the existing bound nodes.
Grouped dynamic trait object types use named `grouped_type` nodes, including `(dyn Error + 'static)`.
A named `grouped_dynamic_type` node retains the inner type level and the complete dynamic trait object and bound nodes.
Ordinary types and function pointer return types accept this bounded grouping. Existing unit and tuple routes remain unchanged.
Grouped scalar types, nested grouping, and grouped cast targets remain unsupported.
Tuple fields accept numeric indices. Where predicates accept qualified type paths and qualified associated-type projections, including a single higher-ranked lifetime binder.
Qualified associated-type projections also work in ordinary types and function pointer return types.
They retain the `type` or `type_no_bounds` wrapper and the complete `qualified_type` node.
Higher-ranked where predicates also accept `for<'a> &'a Type: Bound`.
The complete reference subject uses a named `higher_ranked_reference_type` node with nested `type` and path nodes.
Struct expressions support named fields, shorthand fields, and a final `..base` update.
Field values and nested struct expressions retain named AST nodes.
Named field values also accept `if`/`if let` expressions with `else`, including `else if` chains.
These field routes retain `struct_expression_field` and complete `if_expression` nodes without adding general if operands.
Conditions for `if`, `while`, and `for` exclude unparenthesized struct expressions.
Parentheses, call arguments, and array elements permit struct expressions in these contexts.
It supports async function declarations and blocks, `.await`, and postfix `?` expressions.
Generic async functions also accept a where clause without an explicit return type.
Outer attributes support nested parenthesized metadata and string, integer, float, or boolean values.
Assigned metadata values also accept existing paths and the unit value `()`.
These routes retain complete path nodes, metadata wrappers, and delimiter tokens.
Parenthesized metadata also accepts bare decimal floats, such as `#[rustversion::since(1.80)]`.
Floats retain the existing digits-dot-digits token. Exponents, suffixes, and float separators remain unsupported.
Attributes can appear on local bindings, enum variants, struct fields, const items, and block tail expressions.
Outer attributes also support semicolon-terminated expression and return statements.
Attribute values can contain a macro invocation.
Method calls support bounded turbofish type arguments.
It supports generic function, struct, enum, and impl declarations with type and lifetime parameters, type defaults, and simple bounds. Generic type arguments include lifetime arguments and associated type bindings. Trait declarations support bounded supertraits. Return and parameter types support bounded `impl Trait`. It supports named, tuple, and unit structs, including tuple fields with `pub` or one-segment restricted visibility. Lifetimes are distinct from character literals. Tuple or named enum payloads are supported. It supports inline and external module declarations. Unit expressions use `()`.
Type aliases reuse generic parameters, defaults, bounds, lifetimes, and supported const parameters.
Alias declarations accept both `> =` and adjacent `>=`, with the existing punctuation tokens.
Alias where clauses remain unsupported. Existing nongeneric aliases keep their productions and tree levels.
Tuple structs and enum payloads accept empty fields and one trailing field comma.
Their complete `tuple_fields`, `tuple_field_list`, and `tuple_field` nodes remain intact.
Use trees support nested groups, aliases, and glob leaves. Visibility supports `pub` and restricted paths such as `pub(crate)`. Inner crate attributes and generic type arguments are supported.
Unit types and tuple types retain their existing one-to-three-element routes. Longer tuples use complete `long_tuple_type` counterparts.
Raw pointer types accept `*const` and `*mut` in ordinary types and function pointer returns. The existing bare-star route remains unchanged.
Extern crate items support ordinary crate names or `self`, optional aliases, visibility, and outer attributes.
Crate paths retain their identifier level through named `crate_identifier` counterparts and the exact `keyword_crate` token.

The lexer supports ASCII identifiers and decimal numbers.
Decimal integers permit repeated and trailing underscores after the first digit.
Integer suffixes, other integer bases, and separators in floats remain unsupported.
Ordinary strings and byte strings support raw LF or CRLF line breaks, and escaped LF or CRLF line continuations. Bare CR is not supported.
Quoted literals support simple escapes and exact two-digit `\x` escapes with upper- or lowercase hex digits.
Byte literals accept `\x00` through `\xff`. Ordinary strings and characters accept only `\x00` through `\x7f`.
Character and byte-character literals remain single-line. Unicode escapes remain unsupported.
Raw strings and raw byte strings support zero to three hashes and close at the first matching delimiter.
They retain the complete literal in the existing `string` or `byte_string` token, including an optional ASCII identifier suffix.
Suffixes cannot be a lone underscore. Suffix syntax is checked, but suffix types are not checked.
Raw strings accept byte payloads, including UTF-8. Raw byte strings and other byte literals are ASCII-only.
Raw literals permit LF and CRLF, but not bare CR. Four or more delimiter hashes remain unsupported.
It supports whitespace, line comments, and non-nested block comments.
Keywords are reserved in every position.

This grammar is not a Rust compiler grammar.
Generic declarations and impl headers support bounded where predicates.
Trait declarations support method signatures, default bodies, receiver parameters, generic method parameters, and method attributes.
Traits also support typed associated constant declarations and expression defaults through named `associated_constant` nodes.
Associated constants accept outer attributes. Block defaults remain unsupported, and existing module and block const-item routes remain unchanged.
Default bodies retain `trait_member` and the existing `function_item`, visibility, parameter, type, and block nodes.
They reuse the supported plain, generic, async, and where-clause function forms.
Typed receivers support `self: Type` through the existing `parameter` and `pattern` nodes.
Mutable typed receivers use complete `typed_receiver` nodes for `mut self: Type`.
Borrowed receiver shorthands support explicit lifetimes, including `&'a self` and `&'a mut self`.
Receiver types use the existing type subset; Rust receiver rules are not checked.
Parameters and receivers accept outer attributes before the complete parameter.
Each named `parameter_attributes` node contains one existing `outer_attribute` node.
Repeated attributes use nested `parameter` nodes. This route is nonempty and excludes inner attributes.
Generic trait method signatures accept where predicates, with or without a return type.
Non-generic trait signatures accept where predicates, with or without a return type.
Async trait signatures without a body remain unsupported.
Plain async block functions accept explicit return types.
Generic async block functions also work without a where clause, with or without an explicit return type.
Existing generic where-clause routes and top-level function routes remain unchanged.
Recursive tuple and tuple-struct patterns support function parameters, local bindings, `if let`, and `while let`. Reference patterns support `&pattern`; `&mut identifier` works through a mutable identifier binding, but `&mut` before other pattern forms is unsupported.
For-loop bindings use the existing pattern subset, including tuple patterns.
Nonempty slice binding patterns reuse the existing pattern list and accept a trailing comma.
Slice binding patterns support nested patterns, but omit empty patterns and rest markers.
Unit patterns use complete `tuple_pattern` nodes for `()`, including nested tuple-struct patterns and match arms.
Tuple-struct patterns accept qualified paths and nested patterns.
Tuple-struct patterns also accept a single `..` through a named `tuple_struct_rest` node, as in `ReadHeaderFailed(..)`.
This route omits other fields and a trailing comma. Ordinary tuple and slice rest patterns remain unsupported.
Local, parameter, and tuple bindings also accept the existing named struct patterns.
Identifier-at-pattern bindings retain a `binding_pattern` node, with an optional `mut` prefix.
Identifier bindings with `ref` or `ref mut` retain a distinct `ref_binding_pattern` node.
These bindings also work in tuple-struct fields and direct match arms.
Local bindings also accept `let pattern;` and `let pattern: Type;` without an initializer.
The existing `let_statement` excludes the semicolon. Its enclosing statement retains the semicolon.
Local `let-else` statements are supported.
Ordinary local bindings also accept bare block initializers through named `block_initializer` nodes.
Typed and untyped bindings use separate non-else productions. Outer attributes reuse the existing local statement route.
The `block_initializer` node contains the complete `block`; it does not replace `local_initializer` on existing expression routes.
Direct block initializers before `else` are invalid Rust syntax and remain rejected.
Parenthesized block initializers before `else` are valid Rust syntax but remain unsupported.
Closures keep typed or untyped identifier parameters, multiple parameters, move capture, and expression or block bodies.
Closure parameter heads also accept the supported tuple, tuple-struct, and named struct patterns.
Closures support explicit return types with block bodies, including `move` and zero-parameter forms.
Async blocks support optional `move`. Match expressions support no-struct scrutinees, including chained calls, and empty arm lists.
Match arms support path, wildcard, scalar literal, tuple, tuple-struct, and named struct patterns. Named struct patterns support shorthand fields, mutable shorthand fields, nested field patterns, and one final `..` rest. The rest marker must be last and cannot have a trailing comma. Match arms support `if` guards, expression bodies, block bodies, and `return` bodies. Scalar expression arms require commas between arms; a final scalar arm may omit its comma. Block-bodied arms may omit a comma before the next arm and use a distinct `block_match_arm` node. Match patterns support path alternatives such as `A | B` and the supported ref or identifier-at-pattern bindings. Range, reference, and slice match patterns remain unsupported.
Tuple-struct fields, tuple elements, slice binding elements, and explicit struct-pattern fields accept nested or-patterns.
Named `nested_pattern_alternatives` nodes require a pipe and retain every operand's existing `pattern` node.
They accept an optional leading pipe. Binding `@` and reference `&` bind before each alternative separator.
Plain patterns keep their existing productions. Grouped or-patterns and range alternatives remain unsupported.
The shared pattern rules accept integer, string, character, byte-string, byte-character, and boolean literals in nested patterns.
Direct match literals retain their existing `match_pattern` routes without an extra `pattern` wrapper.
It omits nested comments and Unicode identifiers.
Macro invocations retain recursively balanced delimiter groups and individual tokens.
Macro-invocation types retain `type` or `type_no_bounds`, `macro_type`, and the existing `type_path` nodes.
They reuse the balanced macro groups and token contents, including nested groups and empty contents.
Macro types work in generic arguments, references, tuples, and function pointer return types.
Parenthesized and bracketed item macros require a semicolon. Braced item macros permit a semicolon.
Paths support type arguments after `::`. Functions and structs support ordinary where clauses.
Trait impls support bounded ordinary where clauses.
Macro definitions retain matcher, transcriber, metavariable, substitution, and repetition nodes.
Definitions use braces and semicolon-separated arms, with an optional final semicolon.
Repetitions use parentheses. Comma and semicolon separators are supported with `*` and `+`, but not `?`.
Fragment specifiers currently accept identifier tokens without validating the fragment name or follow-set rules.
Macro matching and expansion semantics are not checked. Dollar escapes and keyword metavariable names remain unsupported.
Plain const functions use the shared const-item prefix at module or block scope.
Generic const functions remain unsupported.
It supports immutable `static` items and the never type `!` in type positions. It omits full numeric literal syntax.
The framework fixture covers only this grammar subset. Most Rust expressions remain unsupported. Where predicates use type-path subjects and simple type or lifetime bounds. Generic where clauses are supported on functions, structs, and impls. Trait methods support declarations and default bodies through the function subset above. Associated types support simple bounds and defaults. Struct expressions omit field attributes and numeric field names.
Types support slices such as `[i32]` and `&[i32]`, fixed arrays with integer lengths, and lifetime-qualified mutable references.
Generic parameter lists also accept `const N: usize` through named `const_generic_parameter` nodes and the existing `generic_parameter` wrapper.
These parameters reuse existing declaration and impl headers. Const defaults and integer const arguments remain unsupported.
Fixed array elements retain their full `type` node in ordinary types and function pointer return types.
Array lengths also accept one identifier through a named `array_length` node, as in `[u8; N]`.
Integer lengths keep their existing direct token route. Qualified paths, expressions, and blocks remain unsupported array lengths.
The grammar does not check Rust types or semantics.
It has no lexer or parser callbacks.

`corpus/valid.rs` contains representative source code. `corpus/control-items.rs` covers immutable statics, the never type, attributed `if` statements, and `else if` statement chains without a final `else`. `corpus/strings-and-patterns.rs` covers multiline strings, escaped line continuation, mutable shorthand struct patterns, and reference patterns in closures and bindings.
`corpus/patterns-and-receivers.rs` covers nested `Ok(())` patterns, unit bindings, typed receivers in an impl, and bounded inclusive ranges.
`corpus/type-projections-and-integers.rs` covers qualified projections in types, an existing where predicate, and decimal integer separators.
`corpus/higher-ranked-references-and-open-ranges.rs` covers a reference predicate after another predicate and open-ended ranges in both expression contexts.
`corpus/semiless-matches-and-attributes.rs` covers bare-match continuation, match postfix operations, attributed statements, and unchanged ordinary expression contexts.
Its `.nodes.tsv` file lists exact node spans without a header. Its `.invalid.txt` file contains one rejected source per line.
`corpus/ranges-projections-and-local-items.rs` covers full ranges, expression projections, const block initializers, attributed local items, three-element tuple types, and binary integers.
Expression projections use `qualified_expression` and an expression path. Type projections retain the existing `qualified_type` node.
Expression projections also accept `<Type>::path`, including `<dyn Trait>::method()` and existing turbofish suffixes.
No-as type projections remain unsupported.
Nonrange comparison nodes separate relational operands from range results in normal, condition, and statement contexts.
The fixture retains all expression wrappers. Its TSV also checks unnamed block and statement nodes.
`corpus/bitwise-and-array-patterns.rs` covers bitwise precedence, compound assignments, tuple for-patterns, fixed array types, and slice binding patterns.
It also covers prefix half-open ranges and existing range and match boundaries.
Its `.nodes.tsv` checks exact named and unnamed wrapper spans, operator tokens, and precedence groups.
Its `.invalid.txt` separates malformed sources from valid forms outside this bounded subset.
`corpus/boolean-metadata.rs` covers boolean values in outer, inner, and nested attribute metadata.
Its rejection probes distinguish malformed delimiters from unsupported metadata syntax that Rustfmt accepts as token trees.
`corpus/macro-types-and-float-metadata.rs` covers macro types and bare or assigned float metadata.
Its `.nodes.tsv` checks exact named and unnamed wrapper spans, nested groups, and individual tokens.
Its `.invalid.txt` separates malformed sources from valid syntax outside this subset.
Attribute token trees can be valid Rust syntax even when this grammar rejects their metadata structure.
`corpus/casts-and-trait-where.rs` covers cast precedence, all expression families, and non-generic trait where clauses.
It also retains recursive binding patterns, projections, generic types, macro types, and float metadata.
Its `.nodes.tsv` checks exact named and unnamed wrapper spans, cast groups, type nodes, and tokens.
Its `.invalid.txt` separates malformed probes from valid unsupported trait signatures and bounds.
`corpus/bindings-receivers-and-trait-bodies.rs` covers uninitialized bindings, lifetime-qualified receivers, nested literal patterns, and default trait bodies.
It includes plain and generic bodies with and without return types and where clauses, plus an attributed body and existing binding routes.
Its `.nodes.tsv` checks full node spans, unnamed wrappers, and tokens.
Its `.invalid.txt` retains malformed probes and valid unsupported ranges, floats, and async signatures.
`corpus/tails-constants-and-rest-patterns.rs` covers valued control tails, associated constants, const parameters, identifier array lengths, and tuple-struct rests.
It retains old integer arrays, let bindings, casts, bare matches, return statements, break statements, and binding patterns.
Its `.nodes.tsv` checks exact new node spans, existing named and unnamed wrappers, and tokens without a header.
Its `.invalid.txt` separates malformed sources from valid unsupported forms at each new boundary.
`corpus/block-arguments-and-initializers.rs` covers block argument positions, trailing commas, methods, qualified calls, nested blocks, and shared array elements.
It covers typed, untyped, attributed, and nested block locals, plus existing closures, block match arms, const blocks, and ordinary initializers.
Its `.nodes.tsv` checks exact block wrapper spans, complete inner expression chains, existing named and unnamed wrappers, and tokens without a header.
Its `.invalid.txt` separates malformed blocks and direct block `let-else` from valid unsupported broader block expressions.
`corpus/grouped-types-and-attributed-parameters.rs` covers grouped dynamic trait objects, dynamic trait bounds, function pointers, attributed parameters, and attributed receivers.
It covers generic async block functions with and without return types, plus existing where-clause, plain, and top-level routes.
Its `.nodes.tsv` checks exact grouped type spans, nested parameter wrappers, attribute nodes, function wrappers, and tokens without a header.
Its `.invalid.txt` separates malformed grouping, parameters, and local functions from valid unsupported bounds, general grouped types, and attribute token trees.
`corpus/function-inner-attributes-and-block-statements.rs` covers repeated inner attributes across all supported function-body signatures, methods, and trait defaults.
It covers bare and outer-attributed block statements before local bindings, control blocks, tails, parenthesized expressions, and arrays.
It retains existing closure, block-initializer, block-argument, const-block, and match-arm routes.
Its `.nodes.tsv` checks complete function-body nodes, statement continuations, expression wrappers, attributes, and tokens without a header.
Its `.invalid.txt` separates malformed attribute placement and block operands from valid unsupported inner-attribute contexts and block suffixes.
`corpus/control-flow-fields-and-nested-patterns.rs` covers delimited or-patterns, binding precedence, field if-values, and no-as expression projections.
Its `.nodes.tsv` checks new nodes, existing named and unnamed wrappers, and individual tokens without a header.
Its `.invalid.txt` separates malformed sources from valid unsupported forms at these boundaries.
`corpus/raw-strings-and-empty-statements.rs` covers bounded raw literals, suffixes, patterns, metadata, macro tokens, and empty statement contexts.
Its `.nodes.tsv` checks complete literal tokens, expression wrappers, statements, and control continuations without a header.
Its `.invalid.txt` separates malformed delimiters, suffixes, and statements from valid unsupported forms.
`corpus/aliases-metadata-and-tuple-fields.rs` covers generic aliases, assigned path and unit metadata, and empty or trailing-comma tuple fields.
It retains old alias, literal metadata, macro metadata, tuple field, and enum payload routes.
Its `.nodes.tsv` checks complete named and unnamed wrapper spans and individual tokens without a header.
Its `.invalid.txt` separates malformed declarations and delimiters from valid unsupported syntax and attribute token trees.
`corpus/macro-statements-and-hex-escapes.rs` covers macro statement boundaries, exact hex escapes, qualified pointers, extern crates, crate paths, and longer tuple types.
Its `.nodes.tsv` checks complete counterpart nodes, named and unnamed wrappers, nested macro contents, and individual tokens without a header.
Its `.invalid.txt` separates malformed boundary probes from valid unsupported Unicode escapes, scalar grouping, and empty unions.
`corpus/framework.rs` covers Axum-style tuple locals, typed move closures, async move blocks, struct expressions, and local struct and use items. Typed receivers and generic trait method signatures are supported. Plain and generic local function items are supported. Local functions support attributes, async declarations, and where clauses, but not visibility. Match expressions support block arms without commas, path alternatives, and return arm bodies, alongside the limits above. It is not a full Axum sample or a full Rust grammar.
Local initializers accept ordinary expressions and `if`/`if let` expressions with `else`.
Non-else local bindings also accept the bare block initializers described above.
No-else `if` initializers remain unsupported because they conflict with the trailing `else` in `let-else`.
Impl blocks can appear as block statements. Their associated type assignments use the existing type-alias node.
`corpus/local-initializers.rs` covers these existing forms; trait and impl semantics are not checked.
