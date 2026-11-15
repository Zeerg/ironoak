void setup();
void client.setup();
void client?.setup();
const discarded = void setup();
const grouped = (void setup());
const twiceGrouped = ((void setup()));
const nested = void (setup());
const doubleVoid = void void setup();
const negated = !void setup();
const additive = void setup() + value;
const equality = void setup() === value;
const asserted = void setup() as Result;
const choice = ready ? void setup() : void cleanup();
consume(void setup(), (void cleanup()));
function discard(): void { return void setup(); }
const callback: () => void = () => void setup();
const parameterArrow = value => void consume(value);
if (ready) void setup(); else void cleanup();
(void setup());
void 0;
const nothing: void = void 0;
type Completion = void;
type MaybeCompletion = void | Item;
type VoidArray = void[];
let pending!: Promise<void>;
type Handler = (value: Item) => void;
type AsyncHandler = () => Promise<void>;
interface Service { setup(): void; }
class Worker { setup(): void { void cleanup(); } }
const voided = voidValue;
client.void();
client?.void();
const properties = { void: value, void() { return value; } };
const voidOnlyProperty = { void: value };
const voidOnlyMethod = { void() { return value; } };
interface ReservedNames { void: Item; void(): void; }
class ReservedMethod { void(): void {} }
interface OptionalReservedNames { void?: Item; readonly void: Item; readonly void?: Item; void?(): void; }
interface FinalReservedName { void?: Item }
class ReservedField { public void: Item; }
class ReservedOptionalField { void?: Item; }
class ReservedInitializedField { void = value; }
class ReservedTypedInitializer { void: Item = value; }
class ReservedDefiniteField { void!: Item; }
class ReservedDeclaredField { declare void: Item; }
class ReservedSignature { void(): void; }
class ReservedAsyncMethod { async void(): Promise<void> {} }
class ReservedGenericMethod { void<T>(value: T): T { return value; } }
class ReservedAsyncGenericMethod { async void<T>(value: T): Promise<T> { return value; } }
class ReservedDecoratedField { @decorate public void: Item; }
class ReservedDecoratedMethod { @decorate public void(): void {} }
const { void: renamed } = source;
const { void: defaulted = fallback } = source;
const reservedConstructor = new api.void();
type ReservedTypeMember = api.void;
const discardedAssertion = value as void;
const groupedArray = ([value]);
([value] + other);
([value]());
([value].length);
([value] as Item[]);
([value] ? left : right);
([value] = source);
const mixedArray = [value, { item }, { key: value }, call(), ...source];
const [first,, [second = fallback], ...rest] = source;
function bindings([first, ...rest]: Item[]) { return first; }
