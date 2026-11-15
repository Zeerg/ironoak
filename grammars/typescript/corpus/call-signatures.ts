interface UnaryCall { (x: string): number; }
interface FinalCall { (item: Item): Item }
type ObjectCall = { (value: Item): Item; };
type FinalObjectCall = { (value: Item): Item };
interface EmptyCall { (): void; }
type EmptyFinalCall = { (): Item };
interface OptionalCall { (value?: Item): Item; }
type RestCall = { (...values: Item[]): Item[] };
interface ObjectBindingCall { ({ value }: Box<Item>): Item; }
type ArrayBindingCall = { ([value]: Item[]): Item };
interface CallbackCall { (cb: () => string): Promise<void>; }
type UnionCall = { (value?: Item): Item | void };
interface MultipleCall { (first?: Item, ...rest: Item[]): Pair<Item, Other>; }
type CommentCall = { (value: /* input */ Item): /* output */ Item; };
interface OmittedCall { (value: Item); }
type OmittedEmptyCall = { () };
interface NeighborCalls { [key: string]: Item; (item: Item): Item; label?: string; (index: number,): Item }
type PredicateCalls = { (value: unknown): value is Item; (value: unknown): asserts value; (value: unknown): asserts value is Item };
interface MethodControls { method(value: Item): Item; optional?(value?: Item): Item; final(): Item }
type FunctionControl = (value: Item) => Result;
