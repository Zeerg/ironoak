# PHP Grammar

This crate builds immutable lexer and canonical LR(1) parser tables for the
shared assembly runtime. `grammar()` returns a process-lifetime
`&'static ironoak_abi::Grammar`. The extension crate owns the C export.
`mode_grammar()` returns the ABI2 descriptor. The extension exports `ironoak_grammar_v2`.

The supported subset accepts empty input, inline text, and multiple PHP blocks.
PHP open tags are case-insensitive and require space, tab, CR, LF, or EOF after `<?php`.
Other prefix continuations remain inline text. `<?=` opens a short-echo statement without that boundary requirement.
Inline text retains named nodes and tokens. All PHP regions use the existing full statement and expression grammar.
PHP tags can cross control-block boundaries. A closing tag can terminate an expression, return, echo, or short-echo statement.
Closing tags include one following LF, CRLF, or CR. Line comments end before a closing tag.
Block comments keep closing-tag text literal. Other omitted-semicolon contexts remain outside this subset.
It supports ASCII identifiers; variables; integer and
decimal literals; single- and double-quoted strings; comments;
functions and anonymous functions with parameters, capture lists, nullable and
union type hints, and defaults; arrow functions; classes, interfaces, traits,
visibility, promoted constructor parameters, static members, methods, class
constant declarations, readonly properties, and typed
properties; blocks; if/elseif/else, while, do/while, for with optional expression lists,
and foreach; return and echo; indexed
and associative arrays; assignment; and precedence-ordered logical,
comparison, coalescing, arithmetic, concatenation, call, indexing, property, and
static member expressions. Member names accept `throw`, `string`, and `class`.
Assignments can appear under supported prefix operators and as binary right operands.
Float literals accept leading or trailing decimal points and signed decimal exponents.
Numeric digits accept single separators. Integer literals also accept hexadecimal, binary, and explicit octal prefixes.
Type hints include the literal types `false` and `true`.
Foreach value bindings accept references, including keyed bindings.
Include expressions accept `include`, `include_once`, `require`, and `require_once`, followed by an assignment expression.
These keywords remain valid in the supported member and variable name positions.
Include expressions work in return values, assignments, arguments, and supported binary right operands.
They retain `include_expression` nodes. Standalone forms use the normal expression-statement rule.
Throw expressions retain `throw_expression` nodes and also work as supported binary right operands.
Standalone yield statements accept empty, value, key-value, and `yield from` forms.
Arrow bodies also accept `yield from` with an assignment-expression operand.
These bodies retain `arrow_body` and `yield_from_expression` nodes, including operand operators and assignments.
Other yield expressions inside expressions remain unsupported.
Labels and `goto` statements retain separate syntax nodes. The grammar does not check label scope or targets.
The word `from` is reserved except in supported member and variable names.
Comparison expressions include the spaceship operator `<=>`.
These expressions retain the assignment below the surrounding operator nodes.
This includes `!$value = load()` and `$ready && $value = load()`.
Coalescing and conditional fallbacks accept assignment expressions.
Assignment operators also include `.=` and the arithmetic `*=`, `/=`, and `%=` forms.
Exponentiation uses right-associative `**` and retains `power_expression` nodes.
It binds above unary signs and casts. Signed exponents and parenthesized assignments are supported.
Compound assignments also accept `**=`. Unparenthesized assignments in exponents remain unsupported.
Casts and type hints accept `object`. The name remains valid after `$` or member access.
Variable expressions also accept these names. It supports casts, `instanceof`, error suppression,
throw expressions, `try`/`catch`/`finally`, `match` expressions, anonymous
classes, null-coalescing assignment, and object creation with or without arguments.
Quoted strings may span lines, but interpolation is not parsed. The grammar
also supports namespace declarations, qualified names, function and constant
imports, aliases, class extension, multiple implemented
interfaces, multiple trait uses, and array return types.
Class declarations support abstract, final, and readonly modifiers with qualified inheritance and interface names.
Readonly classes also accept abstract or final in either order, without duplicate or conflicting class modifiers.
Inheritance, interface, and trait-use targets accept leading namespace separators and retain `class_name` nodes.
Abstract method signatures support an `abstract` prefix, optional public or protected visibility, and optional static modifiers.
These signatures require a semicolon. Other abstract modifier orders remain unsupported.
Conditional branches use blocks to avoid dangling-else ambiguity. Calls accept named and spread
arguments. Arrays accept spread entries, and indexed expressions accept the
append form `$array[]`. Expressions also accept qualified names, including
leading namespace separators, such as `\\Illuminate\\Support\\Collection::class`.
Parameters, properties, and closure captures accept the contextual names
`throw`, `string`, and `class`. Object creation accepts `new static`.
Declaration, class-member, and parameter attributes accept `#[Name]` and `#[Name(...)]`;
one group can contain comma-separated attributes. Attribute arguments support named
values and bounded bitwise-OR chains for flags. Dynamic
members accept `$object->{$expression}` and dynamic method calls such as
`$object->$method(...)`. Arrow functions accept typed parameters, optional return
types, and a `static` prefix. Nullable types accept qualified names, including a
leading namespace separator. Arrow functions also accept coalescing and conditional fallback positions.
Their parameters and bodies retain `arrow_function` nodes. Other low-precedence expression combinations remain bounded.
Parameters accept variadic markers,
and calls accept the first-class callable form `name(...)`.
Dynamic construction from a variable class name, `clone`, and prefix or postfix
increment/decrement are represented as expression nodes. Contextual keyword names
`as`, `array`, `for`, `float`, and `null` are accepted in member and variable
name positions without changing their keyword use elsewhere. Other registered keywords are also valid variable names.
Member names also accept `public`, `protected`, `private`, and `goto`.
Type keywords keep their type role outside these name contexts. `null` is also an
atomic type. This grammar does not treat every reserved word as an identifier in
every PHP name context.
Trait uses support adaptation blocks with qualified `TraitName::method` aliases,
optional visibility changes, visibility-only adaptations, and qualified
`insteadof` rules with one or more excluded traits. Empty adaptation blocks are
also supported. Nullsafe access supports methods and dynamic or braced member
names through `?->`. Object creation accepts leading-qualified names, including
`new \\Name` and `new \\Namespace\\Name`.
Dynamic construction accepts a simple variable class name. It does not model
variable-variable class names or every PHP dynamic-name form.
Prefix and postfix increment/decrement accept variables, member access, static properties, and indexed targets.
Their suffix is not chainable. Direct calls, nullsafe access, and empty append targets are not increment targets.
Parameters accept references, including typed, defaulted, and variadic reference forms.
Named functions and methods accept reference returns. Method signatures include abstract and interface forms.
Promoted parameters accept references, including typed references and defaults.
Typed readonly forms accept visibility before or after `readonly` and an optional default.
Anonymous classes accept attributes between `new` and `class`. Dynamic static calls accept braced member expressions.
Return annotations retain `return_type` and the existing `type` children, or a named pure `intersection_type` of class names.
Return annotations also accept `static` through `return_type`, including methods, reference returns, closures, and arrow functions.
`corpus/static-return-types.php` checks these forms without executing the fixture.
Intersection parameters and mixed union/intersection return types remain unsupported.
`instanceof` accepts simple variable class names, named member chains, `static`, and parenthesized class-name expressions.
Its class operand does not accept unparenthesized calls.
Keyed array references reuse `increment_target` for variables, properties, and indexes.
Call references and unkeyed array references remain outside this bounded subset.
Switch blocks retain `switch_statement` and `switch_case` nodes, including empty fall-through cases and nested switches.
Case labels accept colon and semicolon separators. Alternate `endswitch` syntax remains unsupported.
Break and continue statements accept no level, an integer level, or a parenthesized integer level.
The grammar does not check loop nesting or level values.
Bitwise expressions retain separate AND, XOR, and OR nodes, ordered below equality and above logical AND.
The same precedence applies when the rightmost operand contains an assignment.
Compound assignments also accept `&=`, `^=`, and `|=`.
Static local declarations retain variable nodes and accept comma-separated variables with optional initializers.
Dynamic construction accepts parenthesized class-name expressions, including calls, with optional constructor arguments.
Assignment lists accept one or more leading omitted entries followed by simple variables and an optional trailing comma.
These lists retain `leading_omitted_pattern` nodes. Interior omissions, nested lists, and keyed assignment lists remain unsupported.
Ordinary array literals do not accept omitted entries.
Reference assignments retain `reference_assignment` nodes and accept the existing increment-target forms on the right.
Direct calls, nullsafe members, and empty append targets cannot supply the reference.
Enum declarations accept unit, integer-backed, and string-backed forms with optional interfaces.
Enum cases, methods, trait uses, attributes, and single constant declarations retain syntax nodes.
The grammar does not check enum values, duplicate cases, or interface requirements.
Foreach list bindings support nested nonempty variable lists, references, and one trailing comma.
Keys can be quoted strings or integers. Keyed values can be variables, references, or nested binding lists.
Omitted entries, other key expressions, and arbitrary assignment targets remain unsupported.
Quoted tokens preserve arbitrary backslashes before ordinary characters and
require a matching closing quote. String interpolation is not parsed into
expression nodes.
Nowdocs retain opening labels, literal body lines, and closing labels as syntax nodes.
Labels use ASCII identifiers in single quotes. Header labels require an immediate LF or CRLF newline.
Closing labels can use spaces or tabs, but cannot mix them.
Body lines must contain the closing label's indentation prefix. Blank lines may contain fewer matching indentation bytes.
Additional body indentation remains literal source text. A following identifier byte prevents a close.
Closing labels leave punctuation for normal expression parsing. Empty bodies and successive nowdocs are supported.
Indented closing labels retain their indentation in the closing token.
Heredocs accept unquoted or double-quoted ASCII labels and use the same indentation checks.
Their bodies retain text, supported escapes, simple variables, and braced variable postfix expressions as syntax nodes.
Braced variables support calls, members, indexed access, and nested dynamic-member braces.
Unbraced indexed or member variables, legacy `${...}` interpolation, and nested heredocs remain unsupported.

This is not a complete PHP grammar. It does not parse HTML or Blade syntax inside inline text.
It omits full string interpolation, intersection parameter types, generic types, and
Unicode identifiers. Trait adaptation selectors require qualified trait names.
Class constant declarations are bounded to two constants per declaration.
Catch types accept bounded union names.
The lexer recognizes comments and whitespace between tokens. Keywords are
reserved except for the supported member names and variable expressions.

`corpus/valid.php` covers the original syntax. `corpus/framework.php` covers
the framework-shaped namespace subset. `corpus/stress.php` includes
long identifiers, strings, and comments for lexer workloads. The fixtures are
syntax inputs only; do not execute them.
`corpus/powers.php` covers exponentiation precedence. `corpus/heredocs.php` covers structured heredoc bodies and interpolation.
`corpus/mixed-source.php` covers inline text, cross-tag control blocks, short echo, and comment boundaries.
Host tests cover exact opener boundaries, empty input, and incremental edits around PHP tags.
