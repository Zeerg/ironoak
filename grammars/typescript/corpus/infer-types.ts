type Decorated<T> = T extends Box<infer R> ? R : never;
type Discovered<T> = T extends Discoverable<infer U> ? U : never;
type Dependencies<T> = T extends Array<infer D> ? D : unknown;
type Nested<T> = T extends Box<Array<infer Element>> ? Element[] : never;
type Pair<T> = T extends PairBox<infer Left, infer Right> ? [Left, Right] : never;
type Direct<T> = T extends infer Value ? Value : never;
type UnionCheck<T> = T extends Box<infer A> | Other ? A | Fallback : never;
type IntersectionCheck<T> = T extends Base & Box<infer B> ? B & Extra : never;
type RawUnion = infer U | Other;
type RawIntersection = Base & infer I & Tail;
type Mixed = infer M & Extra | Other;
type Tuple<T> = T extends [infer Head, ...infer Rest] ? Head : never;
type NamedTuple<T> = T extends [item: infer Entry, ...infer Items] ? Entry : never;
type Returned<T> = T extends Box<infer R> ? R extends Other<infer S> ? S : R : never;
type QueryControl = typeof infer;
type QualifiedControl = Box<api.infer>;
type GenericControl<infer> = Item;
type PrefixControl = inferX;
type Commented<T> = T extends Box<infer /* name */ Result> ? Result : never;
const infer = source;
function infer(infer: Item): Item { return infer; }
const object = { infer, infer: infer, infer(infer: Item): Item { return infer; } };
class Owner { infer: Item; infer(infer: Item): Item { return infer; } }
const arrow = (infer: Item): Item => infer;
const template = `${infer}:${value as Box<infer Template>}`;
const asserted = value as Box<infer Asserted>;
const member = object.infer;
function assertInfer(infer: unknown): asserts infer is Item {}
const prefixes = { inferX, inferred: inferX };
type OldQuery<T> = keyof T[];
type OldTuple = [Item, Other?, ...Rest[]];
const oldArrow = (value: Item): Item => value;
const oldQuery = value as typeof object.infer;
