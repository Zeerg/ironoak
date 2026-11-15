interface RecoveredInterface { method<T>(value: T): T; }
interface FinalIdentity { last<T>(value: T): T }
type ObjectIdentity = { apply<T>(value: T): T; };
type ObjectFinal = { finish<T>(value: T): T };
interface ConstrainedMethod { constrain<T extends Item>(value: T): T; }
interface DefaultMethod { fallback<T = Item>(value: T): T; }
interface BoundedDefaultMethod { choose<T extends Item = Item>(value: T): T; }
interface MultipleMethod { pair<T, U>(left: T, right: U): Pair<T, U>; }
type TrailingMethod = { trailing<T,>(value: T): T; };
interface OptionalParameterMethod { optional<T>(value?: T): T; }
interface RestParameterMethod { collect<T>(...values: T[]): T[]; }
interface ObjectParameterMethod { unpack<T>({ value }: Box<T>): T; }
type ArrayParameterMethod = { first<T>([value]: T[]): T };
interface UnionMethod { union<T>(value: T): T | undefined; }
type IntersectionMethod = { merge<T>(value: T): T & Item; };
interface NestedFunctionMethod { callback<T>(value: T): (next: T) => T; }
type ConstructorMethod = { factory<T>(value: T): new (input: T) => Box<T> };
interface EmptyGenericMethod { inferred<T>(value: T); create<T>(): T; }
interface LegacyMethods { plain(value: Item): Item; optional?(value?: Item): Item; final(): void }
type LegacyObjectMethod = { plain(value: Item): Item; final(): Item };
