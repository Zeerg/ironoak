type HeaderOption = string | readonly string[] | boolean | null;
type QualifiedOption = Missing | readonly api.Entry[];
type GenericOption = Missing | readonly Box<Entry>;
type TupleOption = Missing | readonly [Entry, number];
type TupleArrayOption = Missing | readonly [Item][];
type TupleIndexOption = Missing | readonly [Item][Key];
type PostfixOption = Missing | readonly api.Box<Entry>[][Key][];
type RepeatedOption = Base | readonly First[] | readonly [Second] | Tail & Extra;
type LeadingOption = | Start | readonly Following[] | End;
type ArgumentOption = Box<Input | readonly Payload[], Output>;
type NestedOption = { value: Scalar | readonly { item: Entry; }[]; };
type TupleMembers = [Element | readonly Entry[], List | readonly [Nested]];
type DefaultOption<T extends Bound | readonly BoundEntry[] = Fallback | readonly DefaultEntry[]> = T;
function accept(value: Input | readonly ParamEntry[]): Output | readonly ReturnEntry[] { return value; }
const choose = (value: Source | readonly ArrowEntry[]): Result | readonly ArrowResult[] => value;
type Callback = (value: Value | readonly CallbackEntry[]) => Result | readonly CallbackResult[];
function isList(value: unknown): value is Entry | readonly PredicateEntry[] { return true; }
function requireList(value: unknown): asserts value is Entry | readonly AssertEntry[] {}
class OldModifiers { constructor(readonly items: Item[]) {} readonly field: Item[]; }
interface OldProperties { readonly value: Item[]; readonly optional?: Entry[]; (value: Item | readonly CallEntry[]): Result | readonly CallResult[]; }
