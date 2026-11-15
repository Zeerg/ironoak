# TypeScript Grammar Subset

The grammar uses the shared byte DFA and LR parser in assembly.
It builds complete production trees for the supported syntax.
It does not use a declaration scanner or parser callbacks.

Supported syntax includes typed variables, exported variables, functions,
parameters, return types, interfaces with optional properties and parameters,
type aliases with qualified, generic, array, union, and intersection types, and
classes with methods, modifiers, decorators, `extends`, and `implements` clauses. Imports support named imports, aliases, inline `type` specifiers,
`import type` named and namespace imports, side-effect
imports, default imports, namespace imports, and trailing commas. Export lists
support aliases, re-exports, inline `type` specifiers, and nonempty `export type` lists. Qualified names and array suffixes can nest.
Expressions include anonymous, named, and async function expressions; single-identifier arrow functions with expression bodies,
empty-parameter arrow functions with expression or block bodies, async empty-
parameter arrows, unary `await`, additive-expression `as` assertions, compound
assignments, plain backtick literals, `import.meta`, and empty object literals,
object literals with named, shorthand, string-keyed, and numeric properties, spread
properties, arrays, calls, member access, indexing, assignment, arithmetic,
comparisons, logical operators, and increment/decrement. Object literals are
supported in initializers, call arguments, returns, and nested expressions.
Bare expression statements cannot start with an object literal, as in JavaScript.

Object literals also accept `static: expression` through the existing named `nonshorthand_property` node.
This route retains the `static` token, colon, full `expression` subtree, and existing object wrappers.
It works as the first or a later property, including nested objects and properties next to spreads.
Existing expression contexts include returns, call arguments, parenthesized arrow bodies, template substitutions, and default exports.
Ordinary primary objects retain `object_literal`. Parenthesized nonbare objects retain their existing route without that wrapper.
Object `static()` methods and class `static` fields retain their existing productions and trees.
This extension adds one production. It adds no symbol, token, helper rule, lexer mode, or limit change.
It does not add general reserved property names, `static` shorthand properties, or binding properties.
`const value = { static };` and `const { static: flag } = value;` remain unsupported.
`corpus/static-object-properties.ts` contains 20 positive statements, including unchanged method and class-field controls.
Its `.nodes.tsv` file has 150 exact node-text checks and no header.
The checks include unnamed wrappers, empty productions, and tokens, with trailing source whitespace removed.
Each `.invalid.txt` line is one independent rejection probe without comments.
Native TypeScript 5.9.3 syntax checks accept all 20 positive statements without parse diagnostics.
Rejection lines 1–12 and 15–16 target malformed syntax.
Lines 13–14 and 17–20 remain native-valid unsupported forms.
These syntax-only checks do not establish semantic validity.

Numeric value properties reuse `nonshorthand_property` with the existing named `number` token, colon, and complete `expression` subtree.
They work in existing object expression contexts, including nested objects, returns, arguments, arrays, and parenthesized arrow bodies.
Existing decimal, exponent, hexadecimal, binary, octal, and separator token rules apply without changes.
This route adds one production. It adds no symbol, helper, token, lexer mode, or limit change.
Existing object wrappers, unnamed productions, and named flags remain unchanged.
Numeric type properties, binding properties, class fields, methods, and accessor names remain unsupported.
`corpus/numeric-object-keys.ts` has 20 positive statements and 150 unique node-text checks.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all positives without parse diagnostics and confirms every rejection classification.
These checks do not establish numeric property semantics.

Type-only export lists reuse `export_declaration`, `export_names`, `trailing_export_names`, and `export_name` with every token and identifier wrapper.
They accept aliases, multiple names, one trailing comma, and optional `from` string sources.
The route adds four productions. It adds no symbol, helper, token, lexer mode, or limit change.
Ordinary exports, inline type specifiers, type aliases, and imports keep their existing trees and named flags.
Empty lists, type-star exports, namespace exports, default names, string names, and export assignments remain unsupported.
Existing inline type specifiers can also appear inside type-only lists, as in the native syntax parser.
The grammar does not check whether that combination is semantically valid.
`corpus/type-only-export-lists.ts` has 20 positive statements and 150 unique node-text checks.
Its first three statements retain exact forms from repaired old rejection probes.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all positives without parse diagnostics and confirms every rejection classification.
Each repaired old rejection now has one native parse diagnostic.

Required type properties accept `static: boolean;` in interfaces and object types.
The existing named `property_signature` retains `static`, colon, the full `type` subtree, and semicolon.
Existing interface and object-type wrappers, unnamed nodes, tokens, and named flags remain unchanged.
This route adds one production and no symbol, token, helper, lexer mode, or limit change.
It does not add final, optional, comma-terminated, readonly, method, or generic-method `static` members.
General `static` bindings, `static` shorthand properties, and renamed `static` binding properties remain unsupported.
`corpus/static-type-properties.ts` contains 20 nonempty positive statements, including both old exact controls and unchanged value and class controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–12 target malformed syntax; lines 13–20 target native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positive statements without parse diagnostics and confirms all rejection classifications.
Each of the two repaired old probes has one native parse diagnostic.
Parse acceptance does not establish semantic validity.

Plain and exported `const enum` declarations reuse the complete existing enum tree.
The unnamed `declaration` node retains `const` and the named `enum_declaration` child.
Enum members keep existing property names, quoted names, initializers, and an optional final comma.
Empty bodies retain `enum_members`. Initializers retain complete existing expression and type subtrees.
This extension adds one production. It adds no symbol, token, helper, lexer mode, or limit change.
Ambient enums, computed member names, and generic initializer calls remain unsupported.
The grammar does not check const-enum values, constant expressions, or other semantic rules.
`corpus/const-enum-declarations.ts` contains 20 nonempty positive statements, including comments and unchanged enum and variable controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–12 are malformed candidates; lines 13–20 are native-valid unsupported forms.
Native TypeScript 5.9.3 syntax-only checks must confirm the actual corpus classifications.
Parse acceptance does not establish semantic validity.

Control flow includes blockless or braced if/else, while, for/of, for/in, for/await/of, and try/catch/finally statements.
Switch statements retain each case or default clause and its complete statement list.
Clauses permit fallthrough and any order. Duplicate defaults and standalone `break;` parse without semantic checks.
Switch bodies require clauses. A case requires an expression and a colon.
`else` binds to the nearest unmatched `if`; loop bodies keep their matched or unmatched state.
Catch bindings can be omitted. Each try statement requires catch or finally.
Decimal integer literals accept numeric separators between digits.
Decimal literals accept an optional exponent with `e` or `E`, an optional sign, and digits with separators only between digits.
The mantissa keeps its existing integer and fraction syntax. Fractions require digits after the dot and do not accept separators.
Each complete decimal literal retains one named `number` token. This change adds no leading-dot or trailing-dot numeric tokens.
Hexadecimal integer literals accept `0x` or `0X`, at least one hexadecimal digit, and separators only between digits.
Binary integer literals accept `0b` or `0B`, at least one binary digit, and separators only between binary digits.
Octal integer literals accept `0o` or `0O`, at least one octal digit, and separators only between octal digits.
Each complete binary or octal literal retains one named `number` token in existing expression and numeric-type routes.
Binary and octal fractions and exponents are not supported numeric forms. Bigint forms remain unsupported.
The unnamed `invalid_hex_number` token rejects empty prefixes and adjacent ASCII identifier suffixes without adding parser productions.
Valid hex tokens win equal-length matches. Dot property access remains supported.
Adjacent `in` and `instanceof` keywords after hex remain unsupported, even when native syntax-only parsing accepts them.
The unnamed `invalid_binary_or_octal_number` token uses the same ASCII identifier-part boundary as the hex guard.
It rejects empty prefixes, invalid digits, misplaced separators, and adjacent ASCII identifier-part suffixes without adding parser productions.
Valid binary and octal tokens win equal-length matches. Both forms keep dot property access and spaced `in` and `instanceof` operators.
Adjacent `in` and `instanceof` keywords and bigint suffixes remain valid TypeScript forms outside this subset.
The unnamed `invalid_decimal_exponent` token requires an exponent marker and rejects incomplete exponents or adjacent ASCII identifier-part suffixes.
Valid decimal tokens win equal-length matches. The guard does not consume property-access dots or change old non-exponent tokens.
`corpus/binary-and-octal-numbers.ts` covers binary and octal literals and unchanged decimal, hexadecimal, exponent, comment, template, and regex routes.
Its `.nodes.tsv` file lists exact node text, including complete representative expression chains, unnamed wrappers, and tokens, without trailing source whitespace.
Each `.invalid.txt` line is one complete rejection probe without comments. Malformed and valid unsupported forms have separate review classifications.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish numeric semantic validity.
Async function
and method declarations, decorated class methods, fields, parameters, and classes are
supported. Class fields support optional markers and untyped initializers.
Optional typed class fields also accept initializers, including existing modifier, decorator, `async`, `void`, and reserved-property-name routes.
Optional untyped field initializers remain unsupported.
Untyped identifier class fields also accept a semicolon without an initializer, such as `field;` and `@dec public field;`.
These fields reuse `class_member`, recursive `member_modifiers`, `identifier`, and existing decorator trees, with every token and named flag unchanged.
They also work in existing class expressions and template substitutions.
This route does not add optional or definite untyped fields, computed names, keyword-name counterparts, or untyped `declare` fields.
Existing identifier names, including contextual `infer`, keep their current wrappers and token names.
Typed fields, initialized fields, methods, accessors, and class heritage retain their existing productions.
`corpus/untyped-class-fields.ts` covers these fields and unchanged member, decorator, class-expression, and template routes.
Its `.nodes.tsv` file lists exact representative node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one rejection probe with a classification comment.
Lines 1–14 are malformed candidates. Lines 15–30 are intended valid TypeScript forms outside this subset.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type, modifier, or decorator validity.
Computed class fields reuse the named `computed_property` node and its complete expression subtree.
They support required types, typed initializers, untyped initializers, and optional typed fields with or without initializers.
These fields keep existing modifier and decorator routes. `declare` fields require a type and do not accept initializers or optional markers.
Class field names also accept contextual `type`, `of`, `from`, and `meta` through the unnamed `contextual_field_identifier` counterpart.
This counterpart matches the old unnamed `identifier` level. Old field and method names retain their existing nodes and flags.
Contextual fields support the same new field forms as computed fields. This does not add contextual class method names or general binding names.
Computed and contextual fields do not add definite-assignment markers. Existing identifier-based definite fields remain unchanged.
Decorated `declare` fields accept decorators before `declare`, existing member modifiers, an identifier, a required full type, and a semicolon.
This route reuses complete decorator, modifier, identifier, and type trees in class declarations, class expressions, and ambient classes.
It adds one production and no symbol, token, helper, lexer mode, or limit change. Existing trees and named flags remain unchanged.
Initializers, optional or definite markers, computed or contextual names, quoted names, untyped fields, and missing semicolons remain unsupported on this route.
`corpus/decorated-declare-fields.ts` contains 20 nonempty positive statements, including unchanged ordinary decorated and undecorated `declare` controls.
Its `.nodes.tsv` file has 150 unique exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–12 target malformed syntax; lines 13–20 target native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positive statements without parse diagnostics and confirms all rejection classifications.
The native parser treats `declare` before a colon as a property name, so the corresponding malformed probe omits its type.
Parse acceptance does not establish semantic validity.
Decorated identifier fields also accept `!` followed by a required type and a semicolon, with existing member modifiers.
This route adds no initializer, optional marker, computed name, or contextual name.
Named and anonymous class expressions accept nonempty `implements` lists, with or without existing `extends` clauses.
The unnamed `class_expression_implements` counterpart retains `implements` and the complete existing `type_list` subtree.
Old class-expression routes, heritage subtrees, and class bodies remain unchanged.
Arrow bodies also accept a direct named or anonymous `class_expression` through the existing unnamed `arrow_body` node.
This route reuses every existing class member, heritage wrapper, token, and named flag.
The direct class child does not add a `statement_assignment` wrapper. Existing arrow-body trees remain unchanged.
Existing plain, async, typed, generic, and mixed-parameter arrow heads keep their current syntax and limits.
Nested arrows, callbacks, immediate calls of parenthesized arrows, and template substitutions use the same class-expression route.
Direct postfix access, calls, `as`, and `satisfies` after an unparenthesized class body remain unsupported.
Parenthesized class-expression bodies keep their existing expression route. Generic class expressions and trailing `implements` commas remain unsupported.
The native parse-only form `() => class extends {}` also remains unsupported. Native parse acceptance does not prove semantic validity.
This extension adds one production. It does not change `statement_primary`, symbols, tokens, or lexer modes.
`corpus/class-expression-arrow-bodies.ts` contains 20 positive statements, including unchanged block, assignment, and parenthesized-class controls.
Its `.nodes.tsv` file has no header. It lists exact representative node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one rejection probe with a classification comment.
Lines 1–12 are malformed candidates. Lines 13–20 are intended valid TypeScript forms outside this subset.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish class or type validity.
Exports include `export * from` re-exports. The contextual names `of` and
`type` are accepted in variable, expression, import, and export names. The name
`from` is also accepted as an identifier.

Namespace type imports accept `import type * as schema from "./schema";`.
One direct `import_declaration` production retains every terminal and the existing `identifier` alias wrapper.
Value namespace imports keep their existing `import_clause` subtree. Named type imports also remain unchanged.
Aliases use the bounded `identifier` route. Contextual names such as `type`, `of`, `from`, `meta`, and `as` remain unsupported aliases.
Type-only default imports, mixed type-only import clauses, namespace exports, import-equals declarations, and import attributes remain unsupported.
`corpus/namespace-type-imports.ts` contains 20 positive statements with namespace aliases, comments, quoted modules, type queries, and existing import/export controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including complete type chains, unnamed wrappers, empty productions, and tokens.
Checks remove trailing source whitespace. Existing named flags remain unchanged.
Each `.invalid.txt` line is one independent rejection probe. Lines 1–12 are malformed candidates; lines 13–20 are intended native-valid unsupported forms.
Native syntax-only checks must confirm these classifications. The grammar does not check imported bindings or type validity.

Default exports use `export_declaration -> export default expression ;`.
This route reuses the full `expression` subtree and retains existing wrappers and tokens.
Default operands reuse existing calls, objects, arrows, function expressions, and class expressions.
They also reuse parenthesized values, arrays, conditional expressions, binary expressions, `as`, and `satisfies`.
All existing expression limits still apply. This route requires an explicit final semicolon and does not support automatic semicolon insertion.
With a final semicolon, default class and function operands use `class_expression` and `function_expression` in this grammar.
No new default declaration route is added.
Default class and function declarations without final semicolons remain unsupported.
Default interfaces, default enums, `export =`, and additional import/export compatibility forms remain unsupported.
`corpus/default-export-expressions.ts` has 20 source statements: 18 default expressions and two unchanged named/star export controls.
Native TypeScript 5.9.3 syntax checks accept this fixture without parse diagnostics.
Its four native `EmptyStatement` nodes after function and class declarations do not change the 20-statement fixture budget.
Multiple default exports are syntax probes; the fixture does not check semantic validity.
Its `.nodes.tsv` file has 150 exact node-text checks, with trailing source whitespace removed.
Each `.invalid.txt` line is one independent rejection probe without comments.
Native syntax checks report parse errors for lines 1–12 and accept lines 13–20 as valid unsupported forms.

Inline type-only export specifiers use a named `exported_type_name` child under the existing named `export_name`.
They accept `type Item` and `type Item as PublicItem` in plain or mixed lists, including re-exports and trailing commas.
Specifier and alias names use the same bounded `identifier` route as inline type-only imports.
Old `export { type }` and `export { type as Value }` keep their value-export route and every existing wrapper.
Trailing export lists use the unnamed `trailing_export_names` counterpart at the old outer list level, with the same children.
Nontrailing lists keep every `export_names` wrapper. Both routes reject repeated commas and missing specifiers between commas.
Contextual names such as `type`, `of`, `from`, `meta`, and `as` remain unsupported after the modifier.
Whole-list `export type { ... }`, `export type *`, and `export * as` remain unsupported. Reserved export names remain unchanged.
The grammar does not check whether an exported binding exists.
`corpus/inline-type-exports.ts` covers these specifiers and unchanged value exports, aliases, imports, names, and star re-exports.
Its `.nodes.tsv` file lists exact node text, including complete representative wrappers and tokens, without trailing source whitespace.
Each `.invalid.txt` line is one rejection probe without comments. Native syntax-only checks distinguish malformed and valid unsupported forms.

General readonly type prefixes remain unsupported because they conflict with existing readonly parameter modifiers in function types.
Full types accept a bounded readonly form after an existing union member and `|`.
The named `readonly_type` owns `readonly` and its complete `type_postfix` operand, including every array and index suffix.
The unnamed `readonly_intersection_type` retains the one-member intersection level. Surrounding `union_type` trees remain complete.
Later ordinary or readonly union members remain available. Intersections after this readonly member remain unsupported.
General readonly prefixes, first-member readonly full types, and readonly assertion targets remain unsupported.
The trailing-union route adds two helpers and three productions. It adds no token or lexer mode.
The TypeScript-local state budget increases from 49,152 to 57,344 after a confirmed state-limit failure.
Other budgets, grammars, the runtime, and the shared compiler remain unchanged.
`corpus/trailing-readonly-union-types.ts` contains 20 positive statements. Its `.nodes.tsv` file checks 150 unique node ranges.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish readonly type validity.
Existing `optional_type` annotations also accept a direct `readonly_type` after their colon.
This includes variable bindings, runtime parameters, identifier-based function-type parameters, and existing property and accessor routes that use `optional_type`.
The annotation retains its colon and complete readonly operand. It adds no outer `type` wrapper.
Direct readonly return annotations and class-field routes that require a full `type` remain unsupported.
Readonly-first unions, intersection continuations, aliases, and assertion targets remain unsupported.
This annotation route adds one production. It changes no symbol, token, mode, helper, or budget.
`corpus/readonly-type-annotations.ts` has 20 positive statements and 150 unique node-text checks.
Its first statement retains the old readonly-variable rejection probe as a positive control.
The old probe now checks a missing readonly operand. Native TypeScript reports one parse diagnostic for that replacement.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish readonly type validity.
Existing readonly parameter modifiers and readonly properties remain unchanged. Plain types keep their existing productions.
Native syntax-only acceptance of a non-array readonly operand does not prove semantic validity.
Abstract class methods reuse member modifiers and existing semicolon signatures, with or without return types.
Generic semicolon signatures retain generic parameters, runtime parameters, and optional return types.
Async class method signatures also accept a semicolon without a body, with or without generic parameters.
They retain existing modifiers, decorators, name wrappers, runtime parameters, and optional return types.
The grammar does not require an abstract method or an override method to have a body.
The contextual name `override` remains an ordinary identifier through `identifier_name`, `identifier`, and its terminal.
It also works as a class-member modifier. Bindings, shorthand properties, ordinary methods, and property access retain their existing wrappers.
`corpus/readonly-and-member-modifiers.ts` covers abstract and override members, generic arrows, accessors, void names, arrays, division, and anchored regex literals.
Its `.nodes.tsv` file has no header and lists exact node text, including unnamed wrappers and tokens.
Each `.invalid.txt` line is an independent rejection probe with a classification comment.
`Malformed` marks syntax-error candidates. `ValidTS unsupported` marks forms outside this subset, including native parse-only cases.
Native TypeScript syntax-only checks must confirm these classifications. Parse acceptance does not establish type or modifier validity.

Non-generic async `catch` class methods require a body and reuse the existing `class_member` tree.
They retain complete member modifiers, runtime parameters, optional return types, statement blocks, unnamed wrappers, tokens, and named flags.
`catch` remains a direct terminal without an identifier wrapper.
Return annotations reuse existing full types, type predicates, and assertion predicates.
This route adds one production and no symbol, token, helper, lexer mode, or limit change.
Decorated, generic, and bodyless async `catch` methods remain unsupported. Async `try` and `finally` methods remain unsupported.
Existing non-async `catch`, async identifier, and object method trees remain unchanged.
`corpus/async-catch-class-methods.ts` contains 20 nonempty positive statements, including those unchanged controls and class expressions.
Its `.nodes.tsv` file has 150 unique exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–12 target malformed syntax; lines 13–20 target native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positive statements without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish await, async-return, type, or modifier semantic validity.

Chained `as` assertions retain each type target and each complete comparison wrapper.
They work in ordinary, statement, and parenthesized expression contexts.
`corpus/chained-assertions.ts` contains positive cases. Its `.nodes.tsv` file lists expected node text.
`corpus/chained-assertions.invalid.txt` contains independent malformed source lines.
Conditional `as` targets use the named `conditional_type_assertion` node.
The checked type reuses the complete existing `assertion_intersection`. The match reuses the existing `union_type`.
Both result branches retain full `type` trees, including nested conditional types.
All assertion wrappers, tokens, and named flags remain complete. Existing nonconditional assertion trees remain unchanged.
The route adds one named helper and two productions. It adds no token or lexer mode.
The TypeScript-local state budget increases from 40,960 to 49,152. Other budgets, grammars, the runtime, and the shared compiler remain unchanged.
Union, leading-union, and grouped checked types remain outside this route.
`corpus/conditional-type-assertions.ts` contains 20 positive statements. Its `.nodes.tsv` file has 150 unique node-text checks.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish type validity.

The named `satisfies_expression` node retains its left operand, named `satisfies_token`, and complete existing `type` subtree.
It uses the existing `asserted_comparison_expression` level without a second direct comparison route.
Repeated `satisfies` and mixed `as` chains associate to the left. Old `as` productions and trees remain unchanged.
Type operands retain existing unions, intersections, tuples, function types, conditional types, and type queries.
In `value satisfies T extends U ? X : Y`, the conditional belongs to the type operand.
In `value satisfies T ? yes : no`, the existing expression conditional wraps the satisfies expression.
The contextual name `satisfies` works in existing identifier and type-identifier routes, including bindings, properties, methods, and qualified names.
The token uses the existing DEFAULT, template-expression, operand, and assertion-parameter modes. It adds no lexer mode.
The named `statement_satisfies_expression` counterpart supports chains that start with an existing `as` assertion.
Direct bare `satisfies` statements remain unsupported. Parenthesized satisfies expressions use the existing normal expression route.
Ungrouped arithmetic and relational operators after `satisfies` remain unsupported. Parentheses can place arithmetic outside the satisfies expression.
Empty generic arguments, general readonly prefixes, and named optional tuple elements remain unsupported.
Full type operands accept the bounded trailing readonly union form described above.
Bounded constructor type operands use the full type route described below.
The lexer skips newlines and has no automatic semicolon insertion. It does not enforce the no-line-terminator rule before `satisfies`.
This same-line extension adds no newline guard and does not claim native parsing for line breaks before `satisfies`.
`corpus/satisfies-expressions.ts` covers direct and mixed expressions, full types, contextual names, existing modes, and unchanged `as` controls.
Its `.nodes.tsv` file lists exact representative node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one rejection probe with a classification comment.
Lines 1–15 and 24 are malformed candidates. Lines 16–23 and 25 are intended valid TypeScript forms outside this subset.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type validity.

Constructor function types use the named `constructor_type` node directly under the full `type` route.
They accept `new (parameters) => Type`, including empty lists, plain parameters, rest parameters, optional parameters, and trailing commas.
The existing `parameters`, `parameter_list`, and `parameter` nodes retain complete parameter trees, identifier wrappers, tokens, and named flags.
The return `type` owns complete unions, intersections, arrays, nested function types, conditional types, and nested constructor types.
Constructor types work in aliases, fields, tuple elements, generic arguments, and `satisfies` operands through existing full-type contexts.
Tuple assertions also accept constructor elements, such as `value as [new () => A]`.
Generic, abstract, and parenthesized constructor types remain unsupported. Direct `as new () => Item` assertion targets remain unsupported.
Constructor types do not enter `type_atom` or `type_postfix`. Existing runtime `new` expressions and function types keep their prior trees.
This extension adds one named nonterminal and two productions. It adds no tokens, helper rules, or lexer modes.
The first grammar build reached the 16,777,216 table-entry limit. The local TypeScript table-entry cap is now 25,165,824.
The existing 40,960 state and 16,000,000 item caps remain unchanged. Other local limits and shared compiler and runtime code remain unchanged.
The lexer still skips newlines and has no automatic semicolon insertion. This extension adds no newline rules.
`corpus/constructor-types.ts` contains 20 positive statements, including the two formerly rejected constructor controls and unchanged function-type and runtime-constructor controls.
Its `.nodes.tsv` file has 150 checks and no header. It lists exact representative node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one rejection probe with a classification comment.
Lines 1–12 are malformed. Lines 13–20 are valid TypeScript forms outside this subset.
Native TypeScript 5.9.3 syntax-only checks confirmed these classifications. Parse acceptance does not establish type or parameter validity.

Grouped `typeof` type queries use named `parenthesized_type_query` and `typeof_type_query` nodes.
The query retains `typeof`, every `qualified_name` wrapper, identifier wrappers, and tokens.
The existing unnamed `type_postfix` level owns array and indexed-access suffixes, including repeated suffixes.
These queries work in full type contexts, including generic arguments, unions, intersections, `keyof`, tuples, parameters, returns, and `satisfies` operands.
Function assertion return types and tuple assertion elements also use the full type route.
Direct grouped assertion targets remain unsupported because they use the separate `type_assertion` route.
Grouped queries do not enter `type_atom` or accept generic suffixes, such as the malformed `(typeof value)<Item>`.
Nested single-query parentheses, such as `((typeof value))`, remain unsupported. Existing bare queries and grouped unions keep their prior trees.
`corpus/grouped-type-queries.ts` covers these queries and unchanged query, assertion, grouping, and expression routes.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers and punctuation, without trailing source whitespace.
Each `.invalid.txt` line is one rejection probe without comments.
Lines 1–15 are malformed candidates. Lines 16–21 are intended valid TypeScript forms outside this subset.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type validity.

Assertion targets accept `type_assertion` and `keyof_type_assertion` members separated by `&` and `|`.
The named `assertion_intersection` node retains each member and binds more tightly than `assertion_union`.
The named `assertion_target` node wraps an intersection, union, leading-separator counterpart, or function-only assertion subtree.
Each member retains its `type_assertion` node or named counterpart, including single members and pure unions.
Assertion members also accept string literals through the existing `type_assertion` node.
Assertion members accept indexed access through `type_assertion`, such as `RecordType['key']` and `Parameters<Signature>[0]`.
Each index retains its full existing `type` subtree. Empty `[]` suffixes keep their prior production.
Assertions accept one leading `|` or `&`, followed by at least one existing assertion member.
Named `leading_assertion_union` and `leading_assertion_intersection` nodes retain the separator and the complete existing assertion subtree.
Leading unions accept existing unions or intersections. Leading intersections accept existing intersections, not an outer union or function member.
Member wrappers, suffix ownership, and function-only assertion routes remain unchanged. `||` remains a logical operator.
Each later `&` or `|` requires a member on both sides.
`corpus/class-and-leading-assertions.ts` covers these three extensions and unchanged expression routes.
Its `.nodes.tsv` file lists exact representative trees, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line contains one rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type, modifier, or decorator validity.

Tuple assertion members reuse the complete existing `tuple_type` subtree inside `type_assertion`.
They keep every tuple wrapper, child, token, and named flag. Existing tuple syntax and limits remain unchanged.
Array and index suffixes wrap the outer assertion, as in `value as [A][][0]`.
Nested element suffixes stay inside the tuple, as in `value as [A[], B[Key]]`.
Assertion unions and intersections retain `assertion_target`, `assertion_union`, and `assertion_intersection` wrappers.
Grouped expression assertions and spread arguments keep their existing expression subtrees. Tuple assertion members do not add grouped type targets.
The separate `satisfies` route also accepts tuple assertions, as in `value as [A] satisfies Shape`.
`corpus/tuple-assertions.ts` covers these assertions and unchanged type and expression routes.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers and tokens, without trailing source whitespace.
Each `.invalid.txt` line is one complete rejection probe with a classification comment.
Lines 1–24, 37, and 39 are malformed candidates. The other lines are intended valid TypeScript forms outside this subset.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type validity.

Direct `typeof` assertions reuse `qualified_name` inside `type_assertion`, including every name wrapper and token.
Their array and index suffixes wrap the query through the existing recursive `type_assertion` productions.
The named `keyof_type_assertion` counterpart matches the existing named assertion-member level and wraps the complete existing `keyof_type` subtree.
It works as the first or a later union or intersection member. It does not accept outer postfix suffixes.
In `value as keyof T[P][]`, the existing `type_postfix` nodes keep both suffixes inside the `keyof` operand.
In `value as typeof error[]`, the array wraps the query. Nested `keyof` and qualified query names reuse existing type productions.
`keyof T & Other` remains an outer assertion intersection. Function assertion return types keep their own complete type trees.
Bare `keyof`, `typeof`, and `keyof typeof` assertion targets require operands and remain syntax errors.
Grouped assertion targets remain unsupported, including `(keyof T)[]` and `(typeof error)[]` targets.
`corpus/type-query-assertions.ts` covers these assertions and unchanged assertion and expression routes.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers and tokens, without trailing source whitespace.
Each `.invalid.txt` line is one complete rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type validity.

Function assertion targets reuse `function_type`, including generic parameters and complete parameter and return-type subtrees.
The named `function_assertion_intersection` and `function_type_assertion` counterparts retain the existing intersection and member levels.
This function-only route does not add functions to assertion union or intersection member lists.
In `f as () => A | B`, the return type owns the complete union subtree.
Intersection returns use the same rule. They do not become assertion intersections.
Chained assertions retain each target. Grouped calls and grouped arithmetic remain outside the function assertion.
Logical, equality, nullish, and conditional expressions also retain their existing expression levels.
Ungrouped arithmetic and relational operators after an assertion remain unsupported. Use parentheses around the assertion.
Grouped assertion targets, constructor assertion targets, and function type predicates remain unsupported.
`corpus/function-assertions-and-named-tuples.ts` covers function assertions, required named tuples, and unchanged type and expression routes.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers and tokens.
Each `.invalid.txt` line is an independent rejection probe with a classification comment.
Native syntax-only checks must confirm the classifications. Parse acceptance does not establish type validity.

Local and exported variables support `name!: Type` without an initializer.
The name must use the existing identifier-name syntax. Destructured and untyped definite-assignment declarations remain unsupported.
Ordinary and async generic arrows reuse generic parameters and typed arrow parameters.
Their first parameter must use the existing typed-arrow syntax. They support return annotations, expression bodies, and block bodies.
Async generic arrows add only the `async` token before the existing generic-arrow children.
Empty and untyped-first generic arrows remain unsupported. Generic calls remain unsupported.
`corpus/class-fields-and-async-generic-arrows.ts` covers computed and contextual fields, async generic arrows, and unchanged member and arrow routes.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is an independent rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm these classifications. Parse acceptance does not prove type, modifier, or computed-key validity.
`corpus/definite-generic-intersections.ts` tests definite declarations, ordinary generic arrows, assertions, and their expression contexts.
Its `.nodes.tsv` file has no header. It lists expected node names and source text, including unnamed wrappers and tokens.
Its `.invalid.txt` file contains independent grammar-rejection probes, not a list of proven TypeScript syntax errors.
Lines with `unsupported` mark intended valid forms outside this subset. Other probes need native syntax-only classification.
Native parse-only acceptance does not establish semantic validity, including definite-assignment declarations with initializers.

Unparenthesized `async` arrows accept one existing `identifier_name` parameter and an expression or block body.
The lexer skips newlines. It does not enforce the no-line-terminator rule between `async` and its parameter.
The keyword `async` also works as a colon object property, such as `{ async: true }`.
This does not add `async` to shorthand properties or ordinary identifier names.

Return annotations accept `asserts parameter` and `asserts parameter is Type` through `optional_return_type`.
The named `assertion_predicate` node retains the modifier token and the complete parameter subtree.
The named `assertion_type_predicate` counterpart retains the existing `type_predicate` level and the complete existing `type` subtree.
Its unnamed `assertion_parameter_name` and `assertion_parameter_identifier` nodes retain both identifier wrapper levels.
The parameter uses the named `assertion_parameter_token` leaf. It supports ASCII identifiers, including `this` and `asserts`.
Existing lexer keywords remain unsupported as assertion parameters. Their ordinary identifier uses remain unchanged.
The named `asserts_token` replaces only the old identifier token name for this text.
Ordinary bindings, properties, function names, type names, and plain return types keep all existing wrappers and named flags.
The guard starts only when `asserts` follows an operand-mode trigger in DEFAULT, such as the return annotation colon.
Space, tab, and ASCII block comments without line breaks keep the guard active.
Other whitespace and comments end the guard before the next parameter token.
This rejects line breaks after the modifier, including CR, LF, and Unicode line separators inside comments.
Non-ASCII comments between the modifier and parameter remain unsupported, even without a line break.
Assertion predicates in template substitutions remain unsupported. Existing template identifiers and delimiter actions remain unchanged.
Functions, function expressions, class and object methods, overloads, and existing typed-arrow routes share this return annotation.
Single-name untyped predicate arrows and function-type predicates remain unsupported. This does not add new arrow parameter routes.
`corpus/assertion-return-predicates.ts` covers these forms, nested type trees, guard boundaries, and unchanged identifier and expression routes.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one complete rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish parameter or type validity.

Parenthesized arrow parameters support required or optional typed names and defaults.
Untyped defaults support a single parameter or mixed parameter lists, including async arrows.
Single untyped defaults without `async` do not accept return type annotations.
Identifier assignments share a parenthesized wrapper with these defaults.
Member and indexed assignments remain valid grouped expressions, but cannot become arrow parameters.
Ordinary and async arrows accept one nonempty shorthand object parameter, such as `({message,callback}) => callback(message)`.
A single trailing comma inside the object is allowed.
These untyped single-object heads do not accept defaults, rest bindings, renamed properties, or empty objects.
Ordinary arrows also accept exactly one typed, nonempty shorthand object parameter, such as `({value}: Shape) => value`.
A trailing comma inside the object is allowed. A trailing parameter comma is not allowed.
The named `typed_object_arrow_parameter` node retains `candidate_object`, `shorthand_property`, identifier wrappers, tokens, and the complete existing type subtree.
Existing return annotations and expression or block bodies remain available.
Async, generic, multi-parameter, later-parameter, default, empty-object, renamed-property, and rest-object forms remain unsupported.
`corpus/typed-object-arrow-parameters.ts` has 20 nonempty positive statements, including the two repaired probes as unchanged positive controls.
Its `.nodes.tsv` file has 150 exact node-text checks. Its `.invalid.txt` file has 12 malformed probes followed by eight valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positive statements without parse diagnostics and confirms all rejection classifications.
Each of the two repaired old probes has one native parse diagnostic. These checks do not establish semantic validity.
Ordinary and async arrows also accept one untyped array parameter with identifiers, holes, and a trailing comma.
Empty array parameters and arrays with only holes are supported.
Untyped array parameters do not accept defaults, rest bindings, or nested patterns.
The shared `parenthesized_object_candidate` node retains the complete closed-candidate expression chain for objects and arrays.
Its existing `object_candidate_*` nodes remain on both routes. The candidate array contains only identifier expressions and holes.
Array identifier elements retain twelve expression levels through `array_identifier_expression` and its assignment, operator, postfix, and primary wrappers.
Other array values retain the corresponding `array_value_*` expression levels and their complete operand subtrees.
The array-value route excludes only a bare identifier. It includes assignments, shorthand objects, nested arrays, conditionals, calls, and member access.
The first nonidentifier value or spread element selects `noncandidate_array`. That array cannot become an arrow parameter.
Ordinary arrays support identifiers, holes, trailing commas, spread elements, and existing expression operators and suffixes.
`corpus/array-arrow-patterns.ts` covers these forms and unchanged grouped object expressions.
Its `.nodes.tsv` file lists exact source text for named nodes, unnamed wrappers, and tokens.
Each `.invalid.txt` line is an independent rejection probe. Comments separate malformed syntax from valid forms outside this subset.
Native TypeScript syntax-only checks must confirm these classifications. Parse acceptance does not establish binding or type validity.
Ordinary and async arrows also accept lists of at least two closed destructured candidates.
Each parameter is an identifier/holes array or a nonempty shorthand object. Any combination and three or more candidates are supported.
The unnamed, nonempty `candidate_expression_list` retains every existing `object_candidate_*` level for each later parameter.
The first parameter retains the same complete candidate chain. Existing single-parameter wrappers and named flags remain unchanged.
This list does not accept bare names, typed candidates, whole-pattern defaults, rest bindings, nested patterns, or a trailing parameter comma.
It supports existing return annotations and expression, block, or direct class-expression bodies.
`corpus/closed-destructured-arrow-lists.ts` has 20 positive statements, including unchanged single heads, grouped arrays, and a typed array head.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Its `.invalid.txt` file has 20 independent probes. Lines 1–12 are malformed; lines 13–20 are valid unsupported forms.
Native syntax-only checks must confirm these classifications. This fixture does not establish full-file framework gains.
Typed array arrow parameters reuse a closed `candidate_array`, a colon, and the complete existing `type` subtree.
They accept names, holes, trailing commas, and empty arrays in ordinary, async, and generic arrows.
They can be first or later parameters through the existing typed-arrow and mixed-parameter routes.
Existing return annotations and expression or block bodies remain available on these routes.
Each parameter retains `typed_arrow_parameter`, `candidate_array`, all array identifier expression levels, and their tokens and named flags.
This adds no `binding_pattern` or `array_binding_pattern` level. Whole-pattern defaults, rest bindings, element defaults, and nested patterns remain unsupported.
Single untyped array return annotations and array function-type parameters remain unsupported.
`corpus/typed-array-arrow-parameters.ts` has 20 positive statements, including the four repaired probes as unchanged positive controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Its `.invalid.txt` file has 20 independent probes. Lines 1–12 are malformed; lines 13–20 are valid unsupported forms.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type or binding validity.
Async closed heads reuse `parenthesized_default_assignment` or `parenthesized_object_candidate`, including every existing wrapper and token.
Async default-first lists reuse `identifier_assignment` and the nonempty `untyped_arrow_tail`, including typed names, final rest names, and trailing commas.
A lone default with a trailing parameter comma remains unsupported. Empty object heads and array rest bindings also remain unsupported.
These async routes share the complete `optional_return_type`, including type, predicate, and assertion annotations.
Their `arrow_body` retains `statement_assignment` or `statement_block`. Ordinary arrow routes and closed-candidate syntax remain unchanged.
`corpus/async-closed-arrow-heads.ts` covers these forms and unchanged arrows, tuple assertions, comments, templates, and regex literals.
Its `.nodes.tsv` file lists exact node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one rejection probe. Lines 1–16, 18–20, and 24 are malformed.
Line 17, lines 21–23, and lines 25–36 are valid unsupported forms.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish parameter or return-type validity.
The existing lexer skips newlines and has no automatic semicolon insertion or async no-line-terminator guard. These routes do not change this limit.
Later untyped arrow parameters also accept `object_binding_pattern` with an optional whole-pattern initializer.
Ordinary and async lists retain their existing identifier-first, typed-first, or default-first routes.
The later binding retains `untyped_arrow_parameter`, `object_binding_pattern`, `binding_properties`, `binding_property`, and `optional_initializer` nodes.
Nested patterns, renamed properties, property defaults, rest properties, empty objects, and one trailing property comma reuse existing binding productions.
Later parameters and a final parameter comma follow the existing `untyped_arrow_tail` rules.
The initializer retains its `=` token and complete expression tree.
This does not change first-parameter destructuring, typed object parameters, or closed object candidates.
`corpus/later-object-arrow-bindings.ts` includes the RPC callback head with a simple block and representative old default and grouped-object controls.
Its `.nodes.tsv` file lists exact node text for binding trees, expression wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one complete rejection probe. Lines 1–12 are malformed; lines 13–20 are valid unsupported forms.
Rest properties followed by another property or a comma are native parse-only controls, not malformed syntax claims.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish binding or type validity.
Grouped objects remain expressions before operators, calls, member access, assertions, conditionals, and assignments.
Typed rest names retain their parameter type and spread-call body nodes.
Untyped rest arrow parameters support single, mixed, and async parameter lists.
An untyped rest name must be last. It cannot have a default or a following comma.
Each untyped rest name retains an `untyped_rest_arrow_parameter` node.
Existing typed-rest placement rules remain unchanged.
These arrows support expression and block bodies, including async forms.
Typed and untyped names can mix in these parameter lists.
Parenthesized arrows support return type annotations.
Untyped parenthesized arrows support one or more names, including async forms.
Conditional expressions preserve nested branch expressions and right associativity.
One-name untyped arrows without `async` do not yet accept ordinary return type annotations.
Single-name parenthesized predicate arrows remain unsupported because their colon conflicts with conditional expressions.
`corpus/indexed-assertions-and-computed-methods.ts` checks indexed assertions and decorated computed methods.
Function types support parameter lists, return types, and optional generic parameters.
Generic function types reuse the existing generic parameters and identifier-based function-type parameters.
Generic parameters, function-type parameters, and runtime parameters permit one final comma.
Their `trailing_generic_parameter_list`, `trailing_parameter_list`, and `trailing_runtime_parameter_list` nodes retain the complete comma span and inner nontrailing list.
Repeated commas cannot create empty parameters in these lists.
Ambient class declarations accept `declare` before the existing class declaration, including `export declare class`.
They retain the `declaration` and `class_declaration` nodes, class modifiers, heritage, members, and tokens.
Constructor and method signatures reuse existing class-member productions. No separate constructor rule is needed.
Other class and parameter limitations remain unchanged.
Decorated object-binding runtime parameters reuse complete `decorators`, `object_binding_pattern`, `optional_type`, and `optional_initializer` trees.
They retain every nested binding, type, initializer, unnamed wrapper, token, and named flag.
This route adds one production and no symbol, token, helper, lexer mode, or limit change.
It does not accept parameter modifiers before the object binding. Decorated array and rest-object parameters remain unsupported.
Existing decorated identifier parameters and undecorated bindings remain unchanged.
`corpus/decorated-object-parameters.ts` contains 20 positive statements. Its `.nodes.tsv` file checks 150 unique node ranges.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish decorator or parameter validity.
Ambient variable declarations reuse `declaration -> declare variable_declaration` for nonempty `const`, `let`, and `var` lists.
`export declare` uses the existing `export_declaration -> export declaration` route.
Complete variable trees retain bindings, annotations, initializers, definite-assignment forms, wrappers, tokens, and named flags.
This extension adds one production. It adds no symbol, token, helper rule, lexer mode, or limit change.
The grammar does not check ambient or variable semantics.
Empty ambient variable declarations, trailing declarator commas, ambient functions, and namespaces remain unsupported.
`corpus/ambient-variables.ts` contains 20 positive statements with full type queries, function types, comments, and unchanged variable and ambient-class controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Checks remove trailing source whitespace. Existing named flags remain unchanged.
Each `.invalid.txt` line is one independent rejection probe.
Lines 1–12 are malformed. Lines 13–20 are valid TypeScript forms outside this subset.
Native TypeScript 5.9.3 syntax checks confirmed these classifications and all 20 positives.
Parse acceptance does not establish semantic validity.
Ambient type alias declarations reuse `declaration -> declare type_alias_declaration` for plain and generic aliases, including `export declare type`.
They retain the unnamed `declaration` wrapper, `declare`, the named `type_alias_declaration` node, generic parameters, constraints, defaults, trailing generic commas, full `type` subtrees, tokens, and named flags.
This extension adds one production. It adds no symbol, token, helper rule, lexer mode, or limit change.
Ambient interfaces, ambient functions, ambient enums, ambient const enums, and namespaces remain unsupported.
`corpus/ambient-type-aliases.ts` contains 20 positive statements, including comments and unchanged type-alias, ambient-variable, ambient-class, and type-only export controls.
Its `.nodes.tsv` file has 150 unique exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–12 are malformed; lines 13–20 are native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish semantic validity.
Parenthesized array and indexed type assertions reuse `type_assertion -> parenthesized_type [ ]`, `type_assertion -> parenthesized_type [ type ]`, and `parenthesized_type -> ( keyof typeof_type_query )`.
Arrow parameter lists also accept an untyped optional head parameter before a comma-separated parameter tail through `typed_arrow_parameters -> parenthesized_identifier_expression ? , untyped_arrow_tail`, and object literals accept `new: expression` through `nonshorthand_property -> new : expression`.
This extension adds five productions and no symbol, token, helper rule, lexer mode, or limit change.
Bare single-parameter `(data?) => data` arrows, unindexed parenthesized assertion targets (`value as (A | B)`), grouped bare-identifier assertions (`value as (A)[]`), and `new` shorthand or binding properties remain unsupported.
`corpus/parenthesized-assertion-arrays.ts` contains 20 positive statements, including parenthesized union/intersection/function/`keyof typeof` array and indexed assertions, optional arrow parameter heads, `new:` object properties, and controls.
Its `.nodes.tsv` file has 150 unique exact node-text checks, including unnamed wrappers and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–12 are malformed; lines 13–20 are native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish semantic validity.
`corpus/ambient-classes-and-generic-function-types.ts` covers these forms and existing signatures, bodies, names, arrays, and regex literals.
Its `.nodes.tsv` file lists exact node text for named nodes, unnamed wrappers, and tokens.
Each `.invalid.txt` line is an independent rejection probe. Comments distinguish malformed syntax from valid unsupported forms.
Lines 1–29, 31, and 37 are malformed. Lines 30, 32–36, and 38–40 are valid unsupported forms.
Line 31 now tests a missing ambient variable type.
Its former valid form is a positive control in `corpus/ambient-variables.ts`.
Line 37 now tests a missing generic interface method return type after a colon.
Its former valid method form is a positive control in `corpus/generic-interface-methods.ts`.
Native syntax-only checks must confirm the classifications. Parse acceptance does not prove type or modifier validity.
Functions, classes, interfaces, and type aliases support generic parameters.
Generic parameters support `extends` constraints and defaults.
Object types support property and method signatures.
Interface and object-type methods also accept generic parameters immediately after an existing `identifier_name`.
They support existing constraints, defaults, multiple type parameters, and a trailing type-parameter comma.
Runtime parameters retain existing optional, rest, and destructured binding routes.
Return annotations retain existing union, intersection, array, function, and constructor types.
Methods require a semicolon unless they are the final member.
They retain the named `method_signature` or `final_method_signature` child under existing property-signature wrappers.
The complete `generic_parameters`, `runtime_parameters`, and `optional_return_type` subtrees keep their existing nodes, tokens, and named flags.
An omitted return annotation retains an empty `optional_return_type`; it is not a malformed syntax claim.
This extension adds exactly two productions. It adds no symbol, token, helper rule, lexer mode, or limit change.
Old non-generic methods and their wrapper chains remain unchanged.
Optional generic methods and computed generic method names remain unsupported.
The extension adds no generic route for keyword-name counterparts, including `static`, `default`, and `try`.
`corpus/generic-interface-methods.ts` contains 20 positive statements, including unchanged non-generic method controls.
Its `.nodes.tsv` file has 150 exact node-text checks and no header.
The checks include unnamed wrappers, empty productions, and tokens, with trailing source whitespace removed.
Each `.invalid.txt` line is one independent rejection probe with a classification comment.
Native TypeScript 5.9.3 syntax checks accept all 20 positive statements without parse diagnostics.
Rejection lines 1–12 and 15–16 are malformed. Lines 13–14 and 17–20 remain native-valid unsupported forms.
These syntax-only checks do not establish semantic validity.

Non-generic call signatures work in interfaces and object types.
Nonfinal call signatures require a semicolon. The final call signature can omit it.
The named `call_signature` or `final_call_signature` child stays under the existing property-signature wrapper.
Signatures reuse full `runtime_parameters` and `optional_return_type` subtrees, including all existing nodes, tokens, and named flags.
Parameters retain optional, rest, destructured, empty, and trailing-comma forms.
Return annotations can be omitted or use existing types, type predicates, and assertion predicates.
Named methods and `function_type` productions remain unchanged.
This extension adds two named helpers and four productions. It changes no token, lexer mode, or limit.
Comma-terminated call signatures and signature bodies remain unsupported.
`corpus/call-signatures.ts` contains 20 nonempty positive statements, including comments and unchanged method and function-type controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–14 and 17–18 are malformed candidates. Lines 15–16 and 19–20 are intended native-valid unsupported forms.
Native TypeScript 5.9.3 syntax-only checks must confirm the actual corpus classifications.
Parse acceptance does not establish semantic validity.

Generic call signatures reuse the existing call-signature nodes in interfaces and object types.
They add exactly two productions for semicolon and final forms, without new symbols, tokens, modes, or limits.
Generic parameters retain constraints, defaults, and one trailing comma.
Runtime parameters and optional returns retain complete existing wrappers, predicates, assertions, and tokens.
Plain generic expression calls and generic construct signatures remain unsupported.
`corpus/generic-call-signatures.ts` has 20 nonempty positive statements, including all four former rejection forms and unchanged syntax controls.
Its `.nodes.tsv` has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
The four old rejection lines now test missing return types after a colon.
Each new `.invalid.txt` line is one independent rejection probe without comments.
Native TypeScript 5.9.3 accepts all 20 positive statements without parse diagnostics.
It confirms that lines 1–12 are malformed and lines 13–20 are valid unsupported syntax.
Each of the four repaired old probes has one native parse diagnostic.
Parse acceptance does not establish semantic validity.

Non-generic construct signatures work in interfaces and object types, including generic interface containers.
Nonfinal construct signatures require a semicolon. The final construct signature can omit it.
The named `construct_signature` or `final_construct_signature` child stays under the existing property-signature wrapper.
Signatures reuse full `runtime_parameters` and `optional_return_type` subtrees, including all existing nodes, tokens, and named flags.
Parameters retain optional, rest, destructured, empty, and trailing-comma forms.
Returns can be omitted or use existing full types, type predicates, and assertion predicates.
Named methods, call signatures, function types, constructor types, and class constructors remain unchanged.
This extension adds two named helpers and four productions. It changes no token, lexer mode, or limit.
Generic construct signatures, comma-terminated construct signatures, abstract construct signatures, and signature bodies remain unsupported.
`corpus/construct-signatures.ts` contains 20 nonempty positive statements, including two former call-signature rejection probes as positive controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Lines 1–12 are malformed candidates. Lines 13–20 are intended native-valid unsupported forms.
Native TypeScript 5.9.3 syntax-only checks must confirm the actual corpus classifications.
Parse acceptance does not establish semantic validity, including the predicate and assertion return controls.

Computed type properties accept dotted names with an existing `identifier_name` base and at least one property suffix.
Their `computed_type_property` node retains the full `computed_type_*` expression chain, including both postfix levels and the primary level.
These expression counterparts keep the named and unnamed flags of the original expression levels.
Existing value and class members keep `computed_property` unchanged.
They require a value type. They accept an optional `?` and either a semicolon or a comma.
The last computed property can omit its separator and retains `final_property_signature`.
Bare, arithmetic, call, and indexed computed type keys remain unsupported.
Readonly computed properties and computed type method signatures remain unsupported. Existing index and mapped signatures keep their original routes.
`corpus/literals-and-member-signatures.ts` covers these members, hexadecimal literals, and existing decimal, method, field, index, mapped-type, and computed-method routes.
Its `.nodes.tsv` file has no header and lists exact node text, including unnamed wrappers and tokens.
Each `.invalid.txt` line is an independent rejection probe. Comments separate malformed syntax from valid unsupported forms.
Native syntax-only checks must confirm these classifications. Parse acceptance does not prove type or modifier validity.
Generic constructors accept type arguments. Constructors also accept qualified names without type arguments, such as `new api.Socket()`.
Calls and arrays support spread elements with expression subtrees.
Non-null expressions preserve the value expression before `!`.
Object literals support computed keys and ordinary, quoted, or computed methods.
Generator, async, and async generator object methods support the same key forms.
They retain `object_method`, complete key trees, runtime parameters, optional return types, blocks, and prefix tokens.
Their bodies support only existing statements. This does not add `yield`, `yield*`, or generator function declarations.
The `async` colon property keeps its existing route. Bare method names and shorthand properties named `async` remain unsupported.
The lexer still skips newlines. It does not enforce no-line-terminator rules for async methods.
Anonymous and named class expressions support the existing class-member subset and nonempty `extends` clauses.
The unnamed `class_expression_extends` counterpart keeps the existing `class_extends` level and both complete child forms.
Heritage accepts existing types or a qualified name followed by existing arguments, such as `extends Base<Item>` or `extends factory(Base)`.
These forms do not add arbitrary heritage expressions. Class-expression generic parameters and `implements` clauses remain unsupported.
Existing bare class expressions and class declarations retain their prior productions and nodes.
The grammar does not check valid base classes, generator return types, async return types, or computed-key meanings.
Statements still require semicolons. Automatic semicolon insertion remains unsupported.
`corpus/object-generators-and-class-heritage.ts` covers these forms and unchanged object methods, async properties, class declarations, and bare class expressions.
It also covers multiplication, division, templates, and regex literals.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is an independent rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish semantic validity.
Class and object getters accept no parameters and an optional return type.
Class and object setters accept one identifier, object, or array binding with an optional type and default.
A setter may have one trailing comma. It cannot have another parameter, rest, an optional marker, or a return annotation.
Accessors retain `get_accessor`, `set_accessor`, and `setter_parameter` nodes.
The contextual names `get` and `set` remain valid identifiers and ordinary method names.
Object accessors reuse the complete class accessor subtree under `nonshorthand_property`.
The ordinary object route retains `object_literal`, `noncandidate_object`, `noncandidate_object_properties`, property-list wrappers, and all tokens.
Accessors do not enter shorthand-only object routes or object arrow bindings.
Accessor keys use the existing `property_name` subset. Quoted, numeric, and computed accessor keys remain unsupported.
Ordinary quoted and computed object methods and properties keep their existing rules.
Class accessor productions, modifiers, decorators, binding rules, and named flags remain unchanged.
`corpus/object-accessors.ts` covers object accessors, expression contexts, contextual names, bindings, and class regressions.
Its `.nodes.tsv` file has no header. It lists exact node text, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one complete rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish accessor or parameter validity.
Types support string and numeric literals, negative numeric literals, and indexed access.
Type unions and intersections permit one leading separator.
Interface methods permit an optional marker. A final method signature can omit its semicolon and keeps a complete `final_method_signature` subtree.
Final method signatures reuse existing runtime parameters and return types. Generic type methods remain unsupported.
Member access accepts visibility and static modifier words as property names.
Member access also accepts `true` and `false`. These keywords cannot become binding identifiers.
Class fields named `async` retain an `async_field_identifier` wrapper and existing modifiers, types, and initializers.
These fields also reuse existing decorator and typed `declare` routes. General identifiers and async method routes remain unchanged.
Braced C-style `for` loops support an initializer, condition, and update expression.
expressions also support nullish expressions, `typeof`, `in`, and `instanceof`.
Unary `void` accepts an operand in ordinary, statement, and parenthesized expressions.
Calls and member access bind more tightly than `void`.
The `void` keyword cannot become a binding name or a bare value expression.
It remains valid in property access, colon object properties, method names, class fields, and renamed object bindings.
Void types retain `type`, union, intersection, postfix, and atom wrappers.
They also retain three unnamed name wrappers through `void_type_qualified_name`, `void_type_identifier_name`, and `void_type_identifier`.
These wrappers replace the old generic name wrappers without removing a production level.
Property-name contexts reuse the corresponding void name wrappers.
`corpus/void-unary.ts` covers unary contexts, void types, property names, and unchanged array expressions and declarations.
Its `.nodes.tsv` file has no header and lists exact node text, including unnamed wrappers and tokens.
Each `.invalid.txt` line is an independent grammar-rejection probe.
Lines marked `unsupported` describe intended valid TypeScript forms outside this subset.
Native TypeScript syntax-only classification must confirm the probes; parse acceptance does not prove semantic validity.
Other array arrow patterns remain unsupported. Existing declaration and runtime-parameter binding patterns remain unchanged.
Nullish expressions cannot mix with logical operators without parentheses.
Logical assignments `||=` and `&&=` reuse the existing `compound_assignment_operator` route with `??=`.
Ordinary, statement, parenthesized, array-value, and arrow-body expressions retain their existing wrappers and named flags.
Assignment remains right-associative. Existing logical-expression precedence remains unchanged.
The new operators use the same lexer modes and reset actions as `??=`. They do not activate the general-regex operand mode.
Anchored `/^.../` literals remain valid RHS values. General regex literals need an existing operand trigger, such as parentheses.
Direct general-regex RHS values after compound assignments remain unsupported, including inside template substitutions.
The grammar adds no assignment-target or other semantic checks.
Statement expressions accept a bounded parenthesized comma sequence with a nonbare first operand.
The named `sequence_expression` retains complete first and later operand trees and left-associated comma nodes.
The named `parenthesized_sequence_expression` owns the outer parentheses. Only the existing statement-primary route accepts it.
Bare names and closed object or array candidates cannot be first operands unless an existing grouping route makes them nonbare.
Normal initializer, return, argument, array-value, and nested grouping routes do not gain a sequence entry.
This restriction prevents plain generic calls with multiple arguments from being misparsed as comparisons with sequence operands.
The route adds two named helpers and four productions. Tokens, lexer modes, budgets, and existing trees remain unchanged.
`corpus/statement-sequence-expressions.ts` has 20 positive statements and 150 unique node-text checks.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms, including generic-call controls.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish assignment validity.
Bitwise OR uses named `bitwise_or_expression` and `statement_bitwise_or_expression` nodes with complete relational operands.
Repeated OR operators associate to the left. Logical AND accepts OR operands on both sides with native precedence.
Existing parenthesized and array-value expression routes retain the complete new operator tree.
Existing expressions without bitwise OR gain no wrapper. Existing `as` and `satisfies` type unions remain unchanged.
Ungrouped equality, assertion, and nullish mixtures remain unsupported on the new route. Existing parentheses can separate those expressions.
Bitwise AND, XOR, shifts, and power remain unsupported.
The route adds two named helpers and twelve productions. It reuses the existing `|` token and all lexer modes.
Confirmed limit failures require TypeScript-local budgets of 65,536 states, 24,000,000 items, and 33,554,432 table entries.
The runtime, shared compiler, and other grammars remain unchanged.
`corpus/bounded-bitwise-or.ts` has 20 positive statements and 150 unique node-text checks.
Its `.invalid.txt` file has 12 malformed probes followed by eight native-valid unsupported forms.
Native TypeScript 5.9.3 accepts all 20 positives without parse diagnostics and confirms all rejection classifications.
Parse acceptance does not establish operand type validity.
Exponentiation, shifts, general comma expressions, angle-bracket assertions, JSX, and automatic semicolon insertion remain excluded.
`corpus/logical-assignments.ts` contains 20 positive statements with existing assignment, assertion, arrow, template, comment, division, and regex controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including complete operator tokens, unnamed compound-assignment wrappers, and an empty range.
Each `.invalid.txt` line is one independent rejection probe without comments. Lines 1–12 are malformed; lines 13–20 are valid unsupported forms.
Native TypeScript 5.9.3 syntax-only checks must confirm the probes. Parse acceptance does not establish semantic validity.
General ASCII regex literals can follow `=`, `(`, `[`, `,`, `:`, `=>`, `return`, `&&`, `||`, or `??` outside template substitutions.
The logical triggers apply only in root/default contexts. Template-substitution actions remain unchanged.
The operand mode stays active through whitespace, comments, and these trigger tokens. The next ordinary token restores the default mode.
Regex and template openers restore the default caller before pushing their existing modes. Their closing tokens then return to the default mode.
Other routes still require the anchored `/^` opener, including literals inside template substitutions.
Whitespace remains skipped. The parser does not enforce the no-line-terminator rule after `return` or perform automatic semicolon insertion.
Return-value AST coverage requires no line terminator before the expression.
Their bodies accept ASCII text runs, escapes, and character classes. Bodies and escapes exclude raw CR and LF.
Non-ASCII body bytes remain unsupported, including U+2028 and U+2029 line separators.
Character classes retain slash and braces as literal text. Escaped class delimiters remain inside the class.
Isolated lexer modes retain spaces and comment-like text. Regex braces do not change template brace depth.
The named `regular_expression` node retains start, body, and closing tokens through complete body and class production chains.
The closing token includes `/` and all following ASCII identifier-part bytes, including digits, `_`, and `$`.
This keeps adjacent `as`, `in`, and `instanceof` text inside the flag token, as in the native syntax parser.
Operators after a regex require a token boundary, such as whitespace before `as`.
The grammar does not check group syntax, unknown flags, duplicate flags, incompatible flags, or other regular-expression semantics.
Non-ASCII flag bytes remain unsupported.
Outside the operand mode, bare `/` and `/=` keep their existing division and assignment tokens and productions.
Inside that mode, `/=x/` starts a regex. Comments retain longest-match priority and stay skipped.
The first general-regex body token cannot start with `*`. An incomplete `/*` comment cannot become a regex.
Its text token uses `regular_expression_initial_text` beneath the existing body, item, and character wrappers.
Escapes and classes retain their existing nodes. The anchored `/^` route keeps its prior tokens and modes.
`corpus/logical-regex-operands.ts` contains 20 positive statements with logical RHS values and unchanged division, assertion, operand, and template controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed logical wrappers, complete regex tokens, and an empty range.
Each `.invalid.txt` line is one independent rejection probe without comments. Lines 1–12 are malformed; lines 13–20 are valid unsupported forms.
Native TypeScript 5.9.3 syntax-only checks must confirm these classifications. Parse acceptance does not establish semantic validity.
`corpus/anchored-regex-and-nullish-assignment.ts` covers these forms, division chains, and nested templates.
Its `.nodes.tsv` file has no header and lists exact node text, including unnamed wrappers and tokens.
Each `.invalid.txt` line is an independent rejection probe with a classification comment.
`Malformed` marks syntax-error candidates. `ValidTS unsupported` marks forms outside this subset, including native parse-only flag cases.
Native TypeScript syntax-only checks must confirm these classifications. Parse acceptance does not establish regular-expression semantic validity.
Quoted property names now work in type literals and interfaces through `property_signature` and `final_property_signature`.
They accept existing optional markers, semicolon and comma separators, typed final properties, and semicolon-separated readonly properties.
Separated quoted properties can omit their type, as with existing identifier properties. Quoted class fields and type methods remain unsupported.
`corpus/operand-regex-and-quoted-type-keys.ts` covers these forms, operand-mode restoration, division, comments, flags, and nested templates.
Its `.nodes.tsv` file lists exact node text, including unnamed wrappers and tokens. Each `.invalid.txt` line has one classified source probe.
Native syntax-only checks must confirm the classifications. Parse acceptance does not establish regex, property, or type validity.
`corpus/control-members-and-return-regex.ts` covers boolean property names, for/in loops, final methods, async fields, and return regex literals.
Its `.nodes.tsv` file checks complete production levels and tokens. Its `.invalid.txt` file separates malformed syntax from valid unsupported forms.
Expressions support dynamic `import()` calls. Interfaces support string-keyed
index signatures.
Tuple types support empty, plain, optional, and rest elements, with at most one final comma.
Plain and rest elements retain their complete `type` subtrees. Optional elements use only a postfix type before `?`.
The named `optional_tuple_type` node wraps the complete postfix operand, including arrays, indexed access, and supported parenthesized types.
Thus `[A?]`, `[A[]?]`, `[(A | B)?]`, and `[(() => A)?]` retain whole optional elements.
Bare unions, intersections, `keyof` operands, function returns, and conditional branches before `?` have native nullable subtrees, not whole optional elements.
Those nullable forms remain unsupported.
Required named tuple elements accept an existing `identifier_name`, a colon, and a complete `type` subtree.
Each retains a named `named_tuple_element` node inside the existing unnamed `tuple_element` wrapper.
Names retain their existing unnamed wrappers and named tokens.
Required named and bare elements can mix. Tuple lists still permit at most one final comma.
Named optional and named rest elements remain unsupported. Existing bare optional and rest elements remain unchanged.
The grammar does not enforce semantic ordering rules for optional and rest elements.
Tuple lists use separate rules. Shared type-argument and heritage lists keep their existing syntax.
A final object-type or interface index signature can omit its semicolon.
Its `final_property_signature` and `final_index_signature` nodes retain the existing property and index-signature levels, without the semicolon token.
`corpus/tuple-types-and-final-index-signatures.ts` covers these forms and existing types, arrays, signatures, and expressions.
Its `.nodes.tsv` file lists exact node text, including unnamed wrappers and tokens.
Each `.invalid.txt` line contains one complete rejection probe with a classification comment.
Native syntax-only checks must confirm the classifications. Parse acceptance does not prove type validity.
Statement expressions and expression arrow bodies also accept existing template-string and dynamic-import nodes.
`corpus/arrow-template-imports.ts` checks these routes and string-literal assertions with complete expression wrappers.
Its rejection probes label the empty dynamic import separately because the native syntax parser accepts it.
Single-name arrows support block bodies. Contextual `type` and `of` arrow names are accepted.
Statements support `throw`, and parameters support rest names with an optional type.
Decorated fields can have typed or untyped initializers.
Assertions also accept object types and `const`.
Types support parenthesized unions and a final property without a separator.
Parenthesized intersections require at least two operands and retain `parenthesized_nontrivial_intersection`.
The existing recursive intersection rule handles earlier operands, including `(A & B & C)[]`.
Parenthesized unions keep their existing route, including `(A & B | C)`.
General single-type parentheses and parenthesized leading intersections remain unsupported.
Grouped leading unions use `parenthesized_type -> ( leading_union_type )`.
Single and multiple members keep the existing `leading_union_type` and `union_type` subtrees.
Existing type contexts include intersections, suffixes, generic arguments, `keyof`, tuples, type parameters, runtime annotations, function types, and `satisfies`.
One new production preserves every existing wrapper, token, and named flag.
Grouped conditionals, leading-union conditional checks, direct grouped `as` targets, and general readonly prefixes remain unsupported.
`corpus/grouped-leading-union-types.ts` contains 20 positive statements, including nesting, comments, and unchanged grouping controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe.
Lines 1–12 are malformed candidates; lines 13–20 are intended native-valid unsupported forms.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish type validity.
The named `keyof_type` node accepts a postfix type or another `keyof_type`.
Arrays and indexed access bind inside its operand, as in `keyof T[]` and `keyof T[P]`.
The contextual name `keyof` remains valid in bindings, functions, properties, alias names, and qualified suffixes.
It cannot be a bare type name. Plain type names retain three unnamed wrapper levels through `type_qualified_name`, `type_identifier_name`, and `type_identifier`.
These counterparts exclude leading `keyof` and `infer`. Existing value, constructor, and decorator name routes remain unchanged.
Plain and generic assertion names use the same counterparts. Bare `as keyof` is invalid; `as api.keyof` remains supported.
Assertions accept `keyof` operands through `keyof_type_assertion`. Type queries still accept `typeof keyof` through the existing value-name route.
Named class-extension calls use the same type-name counterparts, including `extends api.keyof()`.
Class and interface heritage names that start with `keyof` remain unsupported.
Mapped types accept one `[P in Type]` member, an optional `?`, a required value type, and an optional semicolon.
The named `mapped_type` and `mapped_type_member` nodes retain the complete key and value type subtrees.
Their optional marker and terminator retain unnamed wrappers, including empty productions.
Mapped modifiers, key remapping, comma terminators, and mixed ordinary members remain unsupported.
Conditional types accept `Union extends Union ? Type : Type` through the named `conditional_type` node.
Unions and intersections bind before the conditional. Both branches accept existing types, including nested conditionals.
Parenthesized conditionals and leading-separator conditional checks remain unsupported.
The named `infer_type` node accepts `infer` followed by the existing `type_identifier` wrapper.
It joins types at the intersection level, as in `T extends Box<infer R> ? R : never`.
Unions, intersections, generic arguments, and tuple elements retain their existing wrapper levels.
Ungrouped infer types cannot own array, indexed-access, generic, or qualified suffixes, such as `infer R[]`.
Constrained infer types, single-type parentheses, `keyof infer R`, and direct `as infer R` targets remain unsupported.
The named `infer_token` retains ordinary identifier wrappers in runtime bindings, properties, methods, and qualified type suffixes.
Generic parameter names also accept `infer`. A bare type operand named `infer` remains invalid.
Longer names, such as `inferX`, keep `identifier_token`.
`corpus/infer-types.ts` covers conditional infer types, suffix ownership, contextual names, comments, templates, and existing type controls.
Its `.nodes.tsv` file lists exact node text, including named nodes, unnamed wrappers, and tokens.
Each `.invalid.txt` line is one rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm the classifications. Parse acceptance does not prove type validity.
These forms parse syntax only. Unknown names and invalid mapped-member meanings do not cause semantic checks.
`corpus/type-operators-and-parenthesized-intersections.ts` covers these forms and existing names, types, classes, arrows, and objects.
Its `.nodes.tsv` file lists exact node text for named nodes, unnamed wrappers, and tokens.
Each `.invalid.txt` line is an independent rejection probe. Classification comments distinguish malformed syntax from valid unsupported forms.
Native syntax-only checks must confirm the classifications. Parse acceptance does not prove type validity.
Object-type properties also accept comma separators. Other statements still require semicolons.
Interfaces support extension lists and readonly properties.
Class methods support generic parameters, and typed fields accept definite-assignment markers.
Async class methods support generic parameters. Parenthesized types may wrap a function type.
Typed arrow parameters may have a named type predicate return. Untyped single-parameter predicate arrows remain unsupported.
Predicate types are syntax only; the grammar does not check their meaning.
Optional chains support calls and indexed access.
Class extension accepts a qualified function call, such as `extends PartialType(Base)`.

Call and `new` argument lists allow a trailing comma. Statements require
semicolons. Automatic semicolon insertion is not supported.
Indexed constructor targets require a qualified name, at least one nonempty index, and constructor arguments.
After the first index, targets accept further indexes and dot properties through the existing `property_name` routes.
The unnamed `indexed_constructor_target` matches the existing unnamed constructor-name level and retains the complete `qualified_name` subtree.
Each recursive target node retains its preceding target, brackets, complete `expression`, or dot and property-name subtree.
The ordinary, statement, parenthesized, and array-value primary routes keep their existing levels and named flags.
`new C[x]()` constructs the indexed target. `new C()[x]` indexes the constructed result.
Result property access and calls also remain outside the constructor target. Existing `new C.x()` and generic qualified-name routes remain unchanged.
Targets do not accept call suffixes or optional chains. Generic arguments after indexed targets and constructors without arguments remain unsupported.
Ungrouped nested-new constructor targets remain unsupported.
`corpus/indexed-constructors.ts` covers these targets, argument wrappers, result suffixes, and unchanged constructor and comparison routes.
Its `.nodes.tsv` file lists exact node text, including unnamed wrappers and tokens, without trailing source whitespace.
Each `.invalid.txt` line is one complete rejection probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm the classifications. Parse acceptance does not establish constructor or index validity.
Parenthesized constructor targets reuse the existing `parenthesized_assignment_expression` subtree and require constructor arguments.
They accept supported calls, member access, indexing, class expressions, and nested grouped calls.
All four primary routes retain their existing expression levels, named flags, parentheses, and argument wrappers.
In `new (C())()[x]`, the index belongs to the constructed result. In `new (C[x])()`, the constructor target owns the index.
Single-group bare names, identifier assignments, shorthand objects, and identifier-only arrays remain unsupported constructor targets, such as `new (C)()`.
Generic arguments after grouped targets and constructors without arguments remain unsupported.
`corpus/parenthesized-constructors.ts` covers these targets, class bodies, result suffixes, and unchanged constructor and comparison routes.
Its `.nodes.tsv` file lists exact node text, including unnamed wrappers, empty productions, and tokens, without trailing source whitespace.
Each `.invalid.txt` line is one complete rejection probe without comments. Malformed and valid unsupported forms have separate review classifications.
Native syntax-only checks must confirm these classifications. Parse acceptance does not establish constructor validity.
The grammar omits JSX and general regex literals outside the operand positions listed above.
Object binding patterns support local declarations with renames, defaults, and rest bindings.
Array bindings support local declarations, omitted elements, defaults, nesting, and a final rest binding.
For/of loops accept `let`, `const`, or `var` with identifier, object, or array bindings.
For/in loops use the same declaration bindings. Bare identifier for/in bindings remain unsupported.
Both loop forms retain matched and unmatched bodies. Bare identifier for/of routes remain unchanged.
For/await/of loops accept the same declaration bindings and retain named `for_statement` or `unmatched_for_statement` nodes.
Each loop retains `for`, `await`, parentheses, the declaration keyword, `binding_pattern`, `of`, the complete expression, and its body.
Bare for/await/of bindings remain unsupported. The grammar does not check whether an async context encloses the loop.
For/await/in is invalid. Optional C-style loop clauses remain unsupported.
`corpus/async-iteration-and-exponents.ts` covers these loops, decimal exponents, and unchanged loop, number, regex, and template routes.
Its `.nodes.tsv` file lists exact node text, including unnamed wrappers and tokens, without trailing source whitespace.
Each `.invalid.txt` line contains one complete source probe with a `Malformed` or `ValidTS unsupported` classification comment.
Native syntax-only checks must confirm the classifications. Parse acceptance does not establish async-context or numeric semantic validity.
Runtime function and method parameters accept the existing object and array binding patterns, optional types, and defaults.
Function-type parameters keep their identifier-based syntax. Other destructured arrow parameters remain unsupported.
Property access accepts the keyword `for`, including `Symbol.for(...)`, without allowing it as a variable name.
Backtick literals retain text, escape, and `${expression}` nodes.
Templates can nest. Expression mode tracks braces inside objects and function bodies.
The shared mode stack permits at most 63 nested mode entries after the initial frame.
Template literal types use named `template_literal_type`, `template_type_parts`, and `template_type_substitution` nodes.
Each substitution retains the full existing `type` subtree, including unnamed type wrappers.
Substitutions support unions, intersections, tuples, arrays, generics, objects, functions, conditionals, and nested template literal types.
This extension adds three named nodes and eight productions. It reuses all existing template tokens and lexer modes.
Value literals keep their existing `template_string`, `template_parts`, and expression-based `template_substitution` trees.
General readonly prefixes, unique-symbol prefixes, import types, generic constructors, and grouped constructors remain unsupported.
`corpus/template-literal-types.ts` contains 20 nonempty positive statements, including unchanged value and tagged-template controls.
Its `.nodes.tsv` file has 150 exact node-text checks, including unnamed wrappers, empty productions, and tokens.
Each `.invalid.txt` line is one independent rejection probe without comments.
Native TypeScript 5.9.3 accepts all 20 positive statements without parse diagnostics.
It confirms that lines 1–12 are malformed and lines 13–20 are valid unsupported syntax.
These checks parse source only. Parse acceptance does not establish semantic validity.
Tagged templates retain a complete callee and a `template_string` child.
Their postfix counterparts exclude direct `++` and `--` endings. Parenthesized updates remain valid tag expressions.
Calls, property access, non-null assertions, nested tags, and optional chains keep their complete subtrees.
These forms parse syntax only. Acceptance does not establish valid optional-chain behavior or callable values.
Unary `delete` works in ordinary, statement, grouped, and array-value expressions without checking assignment targets.
The keywords `switch`, `case`, `default`, `break`, and `delete` remain invalid binding names and shorthand properties.
They retain property-name routes for colon keys, member access, type members, class members, and renamed object bindings.
The contextual keyword `is` now uses the same property-only helper as those five keywords.
It supports `Object.is(...)`, dotted and optional member access, object colon keys, object methods, and renamed binding property keys.
Existing consumers also include type properties, optional type methods, computed type keys, enum keys, class fields, class methods, and accessors.
Type-qualified suffixes accept `api.is`. Existing qualified-name suffixes also accept it in constructors, decorators, type queries, and assertions.
These routes retain the existing unnamed `property_keyword_identifier` level and its `is` terminal.
Property-name contexts retain `property_keyword_identifier_name` and `property_name` only where the old keyword counterparts use them.
Qualified suffixes and class-member names do not gain identifier wrappers. Named property and expression nodes keep their existing flags.
Existing type predicates retain `type_predicate -> identifier_name is type` without changes.
The property-only change adds one production. It changes no general identifier, type-identifier, token, lexer mode, or limit.
This pass also repairs a confirmed argument-list defect exposed by the malformed `Object.is(value,, other);` probe.
Arguments permit one final comma, but not holes or repeated commas.
The unnamed `trailing_argument_list` counterpart retains the old outer list level and the complete inner `argument_list` subtree.
Nontrailing lists keep their existing productions, wrappers, children, tokens, and flags.
Seven old TSV checks use the new outer label for text ending with a comma. Their inner nontrailing checks remain unchanged.
This repair adds one unnamed nonterminal and one arguments production, and replaces the recursive trailing-comma production.
Native TypeScript permits `is` as a binding name, but this subset still rejects `const is = value;` and parameter bindings named `is`.
Bare `is` values, leading type names, shorthand properties, shorthand bindings, and untyped `is;` class fields remain unsupported.
Generic object methods and generic type methods named `is` remain unsupported. Existing generic class method routes remain unchanged.
The grammar adds no semantic checks. Property acceptance does not establish callable values, valid types, or valid optional-chain behavior.
`corpus/is-property-names.ts` contains 20 positive statements, including unchanged function and typed-arrow type-predicate controls.
Its `.nodes.tsv` file has 150 exact node-text checks and no header, with trailing source whitespace removed.
Checks retain representative complete expression chains, unnamed keyword-name wrappers, empty productions, and tokens.
Parenthesized nonbare objects retain their old route without an added `object_literal` wrapper.
Each `.invalid.txt` line is one independent rejection probe without comments.
Native TypeScript 5.9.3 syntax checks accept all 20 positive statements without parse diagnostics.
Native syntax checks report parse errors for lines 1–12 and accept lines 13–20 as valid unsupported forms.
These syntax-only checks do not establish semantic validity.
`corpus/switch-delete-and-tagged-templates.ts` covers these forms and unchanged template lexer modes.
Its `.nodes.tsv` file lists exact node text, including unnamed wrappers and tokens.
Each `.invalid.txt` line is an independent rejection probe. `ValidTS unsupported` marks native-valid forms outside this subset.
`as` assertions accept the type targets listed above after a relational expression.
Unparenthesized assertions followed by another relational operator are not
supported; use parentheses.
Identifiers use ASCII. Mapped and conditional types support only the bounded forms listed above.
Enums support named or quoted members, optional values, and a final trailing comma.
Function declarations support overload signatures that end with a semicolon.
Interface member names accept contextual `type`, `of`, and `from`.
Keywords are reserved except for the supported contextual identifier names.
Class properties may use a type or an untyped initializer.
Ambient class fields support `declare` before the existing member modifiers.
Strings use short single or double quotes. Block comments are not nested.
The grammar does not check types, scopes, or runtime behavior.

`corpus/valid.ts` contains representative syntax.
`corpus/stress.ts` contains longer identifiers, strings, and comments.
`corpus/blockless-statements.ts` covers blockless controls and nearest-`else` binding. Malformed controls such as `if (x) else work();`, `while (x) else work();`, and `if (x) let value = 1;` remain invalid. Declarations require a block or a program-level position.
`corpus/generic-assertions.ts` covers generic assertions in declarations,
returns, and parentheses, plus optional access to the keyword property `type`.
`corpus/class-expressions.ts` covers named class expressions in initializers,
call arguments, property values, and parentheses. It also retains anonymous
class expressions and ordinary class declarations.
`corpus/rest-arrows.ts` covers untyped rest arrows and existing arrow and spread forms.
`corpus/rest-arrows.nodes.tsv` lists expected named nodes and exact source slices.
Each line in `corpus/rest-arrows.invalid.txt` is a separate malformed source fixture.
`corpus/class-accessors.ts` covers class accessors and contextual `get` and `set` names.
`corpus/class-accessors.nodes.tsv` lists expected named nodes and exact source slices.
Each line in `corpus/class-accessors.invalid.txt` is a separate malformed source fixture.
`corpus/shorthand-object-arrows.ts` covers shorthand object arrows and grouped object expressions.
Its `.nodes.tsv` file has no header and lists exact node text, including unnamed expression wrappers.
Each line in its `.invalid.txt` file is a separate source fixture.
That file includes malformed arrows and valid TypeScript forms outside this subset.
Rows named `unsupported` include renamed bindings, such as `({a:b}) => b`.
`corpus/async-union-assertions.ts` covers async name arrows, async colon properties, and union assertions in all expression contexts.
Its `.nodes.tsv` file has no header and lists exact node text, including retained expression wrappers and tokens.
Each line in its `.invalid.txt` file is a separate source fixture.
Rows named `unsupported` contain valid TypeScript syntax outside this subset.
