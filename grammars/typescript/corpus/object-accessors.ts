const broken = { get broken() { throw new Error('getter'); }, };
const firstSetter = { set value(value) { record(value); } };
const pair = { get value(): number { return state; }, set value(value: number) { state = value; } };
const laterGetter = { label: 'later', get later(): string { return label; } };
const laterSetter = { label: 'later', set later(value: string) { record(value); } };
const shorthandFirst = { get, set, get current() { return state; }, set current(value) { state = value; }, tail };
const mixed = { get() { return get; }, set(value) { return value; }, get: 1, set: 2, get ready(): boolean { return true; }, set ready(value: boolean) { record(value); }, get, set };
const shorthandLast = { get count() { return state; }, get, set, };
const trailing = { set trailing(value: number,) { record(value); }, };
const objectParameter = { set options({ token }: Options) { record(token); } };
const arrayParameter = { set entries([first]: Item[]) { record(first); } };
const defaults = { set fallback(value: number = 0) { record(value); } };
const defaultTrailing = { set fallback(value = 0,) { record(value); } };
const nestedBinding = { set options({ token: value = fallback }: Options = source,) { record(value); } };
const arrayDefault = { set entries([first = fallback, ...rest]: Item[] = source,) { record(first); } };
const names = { get get(): number { return state; }, set set(value: number) { record(value); } };
const reserved = { get void() { return state; }, set delete(value) {}, get true() { return true; }, set static(value) {} };
const ordinary = { get() { return get; }, set(value) { return value; }, get: get, set: set };
const shorthand = { get, set };
const grouped = ({ get grouped() { return state; } });
const groupedSetter = ({ set grouped(value) {} });
({ get statement() { return state; } });
const array = [{ get entry() { return state; } }, { set entry(value) {} }];
const nested = { outer: { get inner() { return state; }, set inner(value) {} } };
register({ get argument() { return state; }, set argument(value) {} });
function createAccessor() { return { get result() { return state; }, set result(value) {} }; }
const arrow = () => ({ get arrow() { return state; } });
const selected = ({ get selected() { return state; } }).selected;
const shorthandArrow = ({get,set}) => get(set);
const { get, set } = source;
const { get: getter, set: setter } = source;
function localNames(get: number, set: number) { return get + set; }
class ClassAccessors { get value(): number { return state; } set value(value: number) { record(value); } }
class ModifiedAccessors { public static get ready(): boolean { return true; } public static set ready(value: boolean) { record(value); } }
class DecoratedAccessors { @tracked get value(): number { return state; } @tracked set value(value: number) { record(value); } }
class ClassBindings { set options({ token }: Options = source,) {} set entries([first]: Item[]) {} }
class OrdinaryNames { get(): number { return state; } set(value: number) {} get: number = 1; set = 2; }
const Context = class Named { get value() { return state; } set value(value) {} };
const propertyAccess = [source.get, source.set, get(), set(value)];
const ordinaryKeyForms = { 'quoted'() {}, [keys.method]() {}, 'get': value, [keys.value]: value };
