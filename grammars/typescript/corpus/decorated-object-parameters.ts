class RequestLogger { constructor(@Inject(INQUIRER) { constructor }) {} }
class DecoratedPair { constructor(@First @Second(TOKEN) { value }: Box<Item>) {} }
class AliasedDefault { constructor(@Inject(TOKEN) { source: local = fallback, ready = true }: Source = defaults) {} }
class NestedObjects { constructor(@Inject(TOKEN) { outer: { inner: picked = fallback } = {} }: Nested) {} }
class NestedArrays { constructor(@Inject(TOKEN) { values: [first = fallback, , ...tail] }: Rows) {} }
class ObjectRest { constructor(@Inject(TOKEN) { value, ...rest }: RecordType) {} }
class RestOnly { constructor(@Inject(TOKEN) { ...remaining }) {} }
class PropertyTrailing { constructor(@Inject(TOKEN) { value: renamed, }: Shape) {} }
class EmptyBinding { constructor(@Inject(TOKEN) {}: {} = {}) {} }
class FullType { constructor(@Inject(TOKEN) { compound }: (Item | Other)[] & Container = build()) {} }
class InlineType { constructor(@Inject(TOKEN) { handler }: { handler: (value: Item) => Item; }) {} }
class TupleBinding { constructor(@Inject(TOKEN) { entry }: [Item, Other]) {} }
function first(@dec { value }: Item, later: Item) { return value; }
function middle(head: Item, @dec { value }: Item = source, tail?: Item) { return value; }
async function last(head: Item, @dec { value }: Item,): Promise<Item> { return value; }
class Methods { @Trace() public async load(@Inject(TOKEN) { value }: Item): Promise<Item> { return value; } }
const Local = class Named { constructor(head: Item, @Inject(TOKEN) { value }: Item = { value: fallback }) {} };
const expression = async function(@dec { value }: Item): Promise<Item> { return value; };
class IdentifierControl { constructor(@Inject(TOKEN) public value: Item) {} }
function objectControl({ value = fallback }: Item = {}) { return value; }
