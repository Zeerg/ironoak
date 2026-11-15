const issues: readonly StandardSchemaV1.Issue[] = source;
let indexed: readonly api.Store[Key] = source;
const boxed: readonly api.Box<Item>[][Key][] = source;
const generic: readonly Box<Entry> = source;
const tuple: readonly [Entry, number] = source;
const tupleSuffix: readonly [Item][Key][] = source;
const { value: local, ...remaining }: readonly Shape[] = source;
let [first, , ...tail]: readonly Row[][] = source;
class SchemaError { constructor(public readonly issues: readonly StandardSchemaV1.Issue[]) {} }
class Injected { constructor(@Inject(TOKEN) public values?: readonly InjectedEntry[]) {} }
class Bound { constructor(@Inject(TOKEN) { value: picked }: readonly BoundEntry[] = source) {} }
function accept(values: readonly ParamEntry[], optional?: readonly OptionalEntry[]) {}
function spread(...values: readonly RestEntry[]) {}
function destructure({ item }: readonly ObjectEntry[], [head]: readonly ArrayEntry[]) {}
type Callback = (value: readonly CallbackEntry[], ...tail: readonly TailEntry[]) => Result;
interface Options { readonly items?: readonly PropertyEntry[]; "rows": readonly [Row, number]; last: Item }
class Accessors { get values(): readonly GetterEntry[] { return source; } set values(value: readonly SetterEntry[]) {} }
const grouped: readonly (First | Second)[] = source;
type Later = Missing | readonly LaterEntry[];
class Controls { constructor(readonly items: Item[], other) {} readonly field: Item[]; }
