type Options = ({ data?: ParamData } & ParameterDecoratorOptions) | ParamData;
type IntersectionArray = (A & B & C)[];
type IntersectionUnion = (A & B | C);
type UnionIntersection = (A | B & C);
type NestedIntersection = ((A & B) & C);
function configure(options?: ({ data?: ParamData } & ParameterDecoratorOptions) | ParamData): void {}

type Keys<T> = keyof T;
type ArrayKeys<T> = keyof T[];
type IndexedKeys<T, P> = keyof T[P];
type NestedKeys<T> = keyof keyof T;
type MixedKeys<T> = Base & keyof T | Other;
type KeyIntersection<T> = (Base & keyof T);
type QualifiedKey = api.keyof;
type KeyQuery = typeof keyof;
const qualifiedAssertion = value as api.keyof;
type VoidProperty = api.void;
type Without<T, U> = { [P in Exclude<keyof T, keyof U>]?: never };
type RequiredMap<T> = { [P in keyof T]: T[P]; };
type UnionMap<T, U> = { [P in keyof T | keyof U]: T | U };
type XOR<T, U> = T | U extends object ? (Without<T, U> & U) | (Without<U, T> & T) : T | U;
type Check<T, U> = T & Base | U extends Left | Right & Extra ? Yes | Other : No & Tail;
type NestedFalse<T, U> = T extends Base ? Yes : U extends Other ? Next : Last;
type NestedTrue<T, U> = T extends Base ? U extends Other ? Next : Last : No;
type MappedBranch<T> = T extends object ? { [P in keyof T]?: T[P]; } : never;
type MappedValue<T> = { [P in keyof T]: T[P] extends object ? ObjectValue : PlainValue };

type keyof = string;
const keyof = 1;
keyof;
obj.keyof;
function inspectKey(keyof: Item): Item { return keyof; }
function keyof(keyof) { return keyof; }
const keyObject = { keyof, keyof: keyof };
const keyArrow = (keyof: Item): Item => keyof;
class KeyOwner {
  keyof: Item;
  keyof(keyof: Item): Item { return keyof; }
}
class QualifiedKeyOwner extends api.keyof() {}
type OldNames = api.Box<Item>[];
type OldFunction = (value: Item) => void;
type OldUnion = | Item | Other;
type OldIntersection = & Item & Base;
const oldArrow = <T>(value: T): T => value;
const oldObject = { value, item: source };
