type Plain = api.Box<Item>[];
let pending!: Promise<void>;
const generic = <T>(value: T) => value as T & { field: Item };
abstract class HttpAdapter {
  protected abstract close();
  public abstract listen(port: string | number, callback?: () => void): void;
  abstract create<T extends Item>(value: T): Promise<T>;
  abstract prepare<T>();
}
abstract class FileValidator<T> {
  public abstract isValid(file?: T): boolean | Promise<boolean>;
}
let override = 1;
override;
const names = { override };
const object = { override: value, overrideMethod() { return override; } };
const property = object.override;
const { override: renamed } = object;
const { override } = source;
const candidate = ({override}) => override;
({override});
const direct = override => override;
class C { override() {} }
class GenericName { override<T>() {} }
class FieldName { override: string; }
class PublicName { public override() {} }
class RepeatedName { override override() {} }
class Derived extends Base { protected override method(value: Item): Item { return value; } }
interface OverrideNames { override: Item; override(): Item; }
class Context { get(): void {} set(value: Item) {} void(): void {} get state(): boolean { return true; } set state(value: boolean) { record(value); } }
const ratio = override / divisor / 2;
const anchored = /^override$/.test(value);
const items: Item[] = [first, second];
const typed = (override: Item) => override;
