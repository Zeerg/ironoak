interface Unsupported { new (value: Item): Item; }
type Unsupported = { new (value: Item): Item };
interface EmptyConstruct { new (): Item; }
type EmptyFinalConstruct = { new (): Item };
export interface Type<T> { new (...args: any[]): T; }
interface FinalConstruct { new (value: Item): Item }
type OptionalConstruct = { new (value?: Item): Item; };
interface RestConstruct { new (...values: Item[]): Box<Item>; }
interface ObjectBindingConstruct { new ({ value }: Box<Item>): Item; }
type ArrayBindingConstruct = { new ([other]: Item[]): Item };
interface TrailingConstruct { new (left: Item, right?: Other,): Pair<Item, Other>; }
type CallbackConstruct = { new (cb: () => string): () => Item; };
interface UnionConstruct { new (): Item | void; }
type OmittedConstruct = { new (value: Item); };
interface OmittedFinalConstruct { new () }
type CommentConstruct = { new /* head */ (value: /* input */ Item): /* output */ Item; };
interface NeighborConstruct { [key: string]: Item; new (item: Item): Item; (item: Item): Item; method(value: Item): Item; new (index: number,): Item }
type PredicateConstructs = { new (value: unknown): value is Item; new (value: unknown): asserts value; new (value: unknown): asserts value is Item };
type ConstructorControl = new (value: Item) => Result;
class ConstructorControl { constructor(value: Item) {} }
