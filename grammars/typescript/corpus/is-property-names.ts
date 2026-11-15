Object.is(left, right);
const same = Object.is(left, right);
const member = client.is;
const optional = client?.is?.(left, right);
const keyed = { is: value, nested: { is: fallback } };
const methods = { is(value: Item): Item { return value; } };
const { is: renamed, other: { is: nested = fallback } } = source;
interface IsProperties { readonly is?: Item; [Symbol.is]: Item; }
interface IsMethods { is?(value: Item): Item; }
type IsFinal = { is(value: Item): Item };
type IsQualified = api.is;
type IsQuery = typeof api.is;
const created = new api.is();
enum IsEnum { is = 1 }
class IsFields { is?: Item = value; }
class IsMethodsControl { is(value: Item): Item { return value; } }
class IsAccessors { get is(): Item { return value; } set is(value: Item) {} }
const grouped = ({ is: true });
function isItem(value: unknown): value is Item { return Object.is(value, sample); }
const predicate = (value: unknown): value is Item => Object.is(value, sample);
