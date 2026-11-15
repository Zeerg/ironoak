const methods = { *values(value: Item = fallback,): Item { return value; }, *'quoted-values'() {}, *[keys.values]() {}, async load(value: Item): Promise<Item> { return value; }, async 'quoted-load'() {}, async [keys.load]() {}, async *[Symbol.asyncIterator]() {}, async *values(value: Item): Item { return value; }, async *'quoted-stream'() {} };
const ordinary = { method(value: Item): Item { return value; }, 'quoted-method'() {}, [keys.method]() {}, async: true };
const mixed = { async: false, async *[key]({value}: Box<Item>, [first]: Item[]): Item { return value; }, async ready(): boolean { return true; }, *items() { return source; } };
const reserved = { *void() {}, async delete() {}, async *true() {} };
register({ async *[Symbol.asyncIterator]() {} });
function createIterator() { return { async *[Symbol.asyncIterator]() {} }; }
const template = `${({ async *[key]() {} })}`;
const regex = { async *[key]() { return /plain/.test(value); }, async load() { return /^ok/.test(value); } };
const product = left * right;
left * right;
const starText = `async *[key]() {}`;
const division = total / count;
const regexControl = /plain/.test(value);
function createModuleRef() { return class extends ModuleRef { constructor() { super(); } }; }
const anonymous = class extends Base<Item> {};
const named = class Named extends api.Base<Item> { method(value: Item): Item { return value; } };
const factory = class extends make(Base) {};
const namedFactory = class NamedFactory extends api.make(Base, options,) {};
register(class extends ModuleRef {});
const provider = { useClass: class Provider extends ModuleRef {} };
const grouped = (class Grouped extends Base {});
(class StatementClass extends Base {});
const bareAnonymous = class {};
const bareNamed = class Bare { value(): number { return 1; } };
class Declaration extends Base<Item> { constructor() { super(); } }
class FactoryDeclaration extends make(Base) {}
