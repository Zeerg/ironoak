type Empty = [];
type Pair = [A, B];
type SingleTrailing = [A,];
type PairTrailing = [A, B,];
type Optional = [A?];
type OptionalArray = [A[]?];
type OptionalIndexed = [A[Key]?];
type OptionalUnion = [(A | B)?];
type OptionalIntersection = [(A & B)?];
type OptionalFunction = [(() => A)?];
type OptionalFirst = [A?, B];
type RestAndOptional = [...A[], B?];
type RestAndOptionalTrailing = [...A[], B?,];
type LoggerArguments = [...any, string?];
type ApplicationArguments = [any, any?];
type Rest = [...A[]];
type RestUnion = [...A | B];
type Nested = [[A, B?], ...C[]];
type TupleArray = [A, B][];
type TupleIndex = [A, B][0];
type TupleKeys = keyof [];
type ComplexElements = [A | B, A & B, keyof A, () => A, A extends B ? C : D];
type GenericTuple = Box<[A, B?]>;
type BareIndex = { [leader: string]: number[] };
type PriorProperty = { value: A; [leader: string]: number[] };
type PriorIndex = { [leader: string]: number[]; [offset: number]: A };
interface FinalIndex { [leader: string]: number[] }
interface MixedIndex { value: A; [leader: string]: number[] }
type TupleIndexValue = { [leader: string]: [A, B?] };
function leaders(): { [leader: string]: number[] } { return {}; }
function configure(args: [any, any?]): [...any, string?] { return args; }
type OldTypes = Box<A, B> | (A & B)[];
type OldFunction = (value: A) => B;
type OldIndex = { [leader: string]: number[]; value?: A };
interface OldInterface extends A, B { [leader: string]: number[]; value: A; }
const oldArray = [first, second,];
const oldRegex = consume(/path/) / scale;
const oldTemplate = `value ${total / count}`;
