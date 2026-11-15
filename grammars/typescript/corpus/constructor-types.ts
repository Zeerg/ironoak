type EmptyConstructor = new () => Item;
type ReplConstructor = new (replContext: ReplContext) => ReplFunction;
type RestConstructor = new (...args: any[]) => T;
type OptionalConstructor = new (value: Item, options?: Options,) => Result;
type UnionConstructor = new () => A | B;
type IntersectionConstructor = new () => A & B;
type ArrayConstructor = new () => Item[];
type FunctionConstructor = new () => (value: Input) => Output;
type ConditionalConstructor = new () => A extends B ? C : D;
type ConstructorTuple = [new () => A, new (value: B) => C,];
const constructorCheck = value satisfies new () => Item;
const tupleConstructorCheck = value as [new () => A];
interface Factories { create: new (input: Input) => Output; }
class FactoryStore { ctor: new (...args: any[]) => Item; }
type NestedConstructor = new () => new (value: Item) => Result;
type GenericResultConstructor = new (source: Box<Item>) => Promise<Item | void>;
type IndexedResultConstructor = new () => Registry[Key][];
type TupleResultConstructor = new () => [A, B?];
type FunctionControl = (value: Item) => Result;
const runtimeConstructorControl = new Factory(item);
