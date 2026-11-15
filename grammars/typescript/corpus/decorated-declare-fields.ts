class Plain { @Field declare value: Item; }
class Called { @Field() declare count: number; }
class Dotted { @schema.Field declare label: string; }
class Multiple { @First @Second() declare entry: schema.Item[]; }
class PublicField { @Field() declare public value: Item; }
class ProtectedField { @Field declare protected readonly payload: Box<Item>; }
class PrivateField { @schema.Field() declare private cache: Item | Other; }
class StaticField { @Field declare public static readonly store: Left & Right; }
class ObjectField { @Field declare options: { enabled: boolean; }; }
class FunctionField { @Field declare transform: (value: Item) => Result; }
class TupleField { @Field declare pair: [Item, Other]; }
class ArrayField { @Field declare matrix: Item[][]; }
class Generic<T> { @Min(0) declare age: number; @Field declare item: T; }
const Anonymous = class { @Field() declare value: Item; };
const Named = class Local { @schema.Field declare value: schema.Item; };
declare class Ambient { @Field declare value: Item; }
export declare class AmbientExport { @Field() declare readonly items: Box<Item[]>; }
class Ordinary { @Field public value: Item; }
class Undecorated { declare readonly value: Item; }
class Mixed { declare first: Item; @Field() declare second: Other; @Field third: Result; }
