type T = { static: boolean; };
interface T { static: boolean; }
interface Required { before: string; static: Item; after: number; }
interface Union { static: Item | Other; }
type Intersection = { static: Left & Right; };
interface FunctionProperty { static: (value: Item) => Result; }
type ObjectProperty = { static: { value: Item; nested: { static: boolean; }; }; };
interface GenericProperty<T> { static: Box<T>; }
type ArrayProperty = { static: Item[][]; };
type GroupedProperty = { static: (Left | Right)[]; };
const typed: { static: boolean; } = { static: true };
function consume(value: { static: Item; }): { static: Result; } { return { static: result }; }
type Embedded = Box<{ static: Item; }>;
type EmbeddedArray = { static: Item; }[];
interface Outer { options: { static: boolean; }; }
type FullFunction = { static: <T extends Item>(value: T) => Box<T>; };
type Qualified = { static: schema.Item[]; };
type OptionalNeighbors = { optional?: Item; static: boolean; final: Result };
const valueControl = { static() { return true; } };
class StaticControl { static enabled: boolean = true; }
