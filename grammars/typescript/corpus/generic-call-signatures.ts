interface Unsupported { <T>(value: T): T; }
type Unsupported = { <T>(value: T): T };
interface Unsupported { <T>(value: T): T; }
type Unsupported = { <T>(value: T): T };
interface FinalGeneric { <T>(): T }
type SemicolonGeneric = { <T, U>(left: T, right: U): Pair<T, U>; };
interface ConstrainedGeneric { <T extends Item>(value: T): T; }
type DefaultGeneric = { <T = Item>(value: T): T };
interface TrailingGeneric { <T extends Item = Item, U = T,>(left: T, right?: U,): Pair<T, U>; }
interface OverloadedGeneric { <T>(value: T): T; <U>(value: U, count: number): U[]; <V>(): V }
type RestGeneric = { <T>(first?: T, ...rest: T[]): T[] };
interface ObjectGeneric { <T>({ value }: Box<T>): T; }
type ArrayGeneric = { <T>([value]: T[]): T };
interface OmittedGeneric { <T>(value: T); <U>() }
type RichGeneric = { <T>(value: T): T | undefined; <U>(value: U): { item: U; }; <V>(): (next: V) => V };
interface PredicateGeneric { <T>(value: unknown): value is T; <U>(value: unknown): asserts value; <V>(value: unknown): asserts value is V }
interface LegacyCalls { (value: Item): Item; (): Item }
type LegacyMembers = { new (value: Item): Box<Item>; method<T>(value: T): T; final(): Item };
const legacyArrow = (value: Item) => value;
const legacyCall = make();
