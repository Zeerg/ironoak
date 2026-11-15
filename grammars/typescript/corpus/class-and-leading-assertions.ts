const Anonymous = class implements Contract { method() {} };
const Named = class Local implements Contract {};
const Derived = class extends Base implements Left, Right {};
const NamedDerived = class LocalDerived extends api.Base<Item> implements api.Contract<Item>, Other { field: Item; };
const Factory = class extends make(Base) implements Contract { constructor() { super(); } };
const NamedFactory = class FactoryClass extends api.make(Base, options,) implements Contract {};
const unsupported = class extends Base implements Contract {};
register(class implements Contract {});
const provider = { useClass: class Provider implements Contract {} };
const Grouped = (class GroupedClass extends Base implements Contract {});
function makeProxy() { return class implements MiddlewareConfigProxy { method() {} }; }
class Decorated { @dec field!: number; }
class Modified { @dec public field!: number; @dec static count!: number; }
class TypedFields { @dec readonly payload!: api.Box<Item>[]; @dec callback!: () => void; }
class Multiple { @Type(() => Number) @IsInt() limit!: number; }
const DecoratedExpression = class implements Contract { @dec field!: Item; };
const one = value as | A;
const pair = value as | A | B;
const intersection = value as & A & B;
const singleIntersection = value as & A;
const mixed = value as | A & B | C;
const query = value as | typeof api.source[] | Other;
const keys = value as | keyof T[P][] | Other;
const tuple = value as | [A, B,][][0] | C;
const indexed = value as & Options['key'] & Contract;
const literal = value as | 'ready' | 'done';
const oldConstant = value as const;
value as | A | B;
value as & A & B;
const groupedUnion = (value as | A | B);
const groupedIntersection = (value as & A & B);
const array = [value as | A, value as & B];
const object = { value: source as | A | B };
function convert() { return value as | A | B; }
const arrow = input => input as & A & B;
const chained = value as | A | B as & C;
const formerUnion = request as | First | Second;
const formerIntersection = request as & First & Second;
const oldTuple = value as [A, B][0] as typeof api.source[];
const oldClass = class extends Base { method() {} };
const oldFunction = value as () => Item;
const oldArrow = async (item = 0) => item;
