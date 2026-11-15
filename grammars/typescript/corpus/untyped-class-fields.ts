class Plain { field; }
class Public { public client; }
class Hidden { private cache; protected state; }
class Shared { static count; readonly payload; }
class Modified { public static readonly store; }
class Decorated { @dec field; }
class ClientFields { @Client(clientMetadata as any) public client; }
class Marked { @dec protected readonly value; }
class Tagged { @first @second() private static readonly slot; }
class Contextual { infer; }
class Sequential { first; second; }
class Inherited extends Base implements Contract { protected field; }
const Anonymous = class { field; };
const Named = class Local { @dec public field; };
const Nested = class Outer { inner = class Inner { value; }; };
register(class { @dec readonly field; });
const provider = { useClass: class Provider { field; } };
function make() { return class { field; }; }
const template = `${class { field; }}`;
class Typed { field: Item; optional?: Item; definite!: Item; }
class Initialized { value = source; typed: Item = source; optional?: Item = source; }
class DecoratedTyped { @dec public field: Item; @dec readonly fieldWithValue = source; }
class Methods { field; method() {} @dec public marked(): Item { return source; } }
class Accessors { field; get value(): Item { return source; } set value(value: Item) {} }
const Existing = class extends Base implements Contract { typed: Item; method() {} };
class ComputedControl { [key]: Item; type: Item; }
class DeclaredControl { declare readonly typed: Item; }
class InferControl { infer; method(infer: Item): Item { return infer; } }
class Commented { /* name */ field /* end */; @dec /* modifier */ public /* field */ client; }
@sealed class ClassDecorator { @dec field; }
class TypedMixed { @dec public optional?: Item = source; @dec definite!: Item; }
