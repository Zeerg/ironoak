expect(value).to.be.true;
object.false;
const booleanProperty = object.true;
const optionalBoolean = object?.false;
const groupedBoolean = (object.true);
const arrayBoolean = [object.false];
for (const name in object) use(name);
for (let name in object) if (ok) use(name); else other(name);
for (var name in object) { use(name); }
for (const {name} in object) use(name);
for (let [name] in object) use(name);
if (outer) for (let name in object) if (inner) use(name); else other(name); else finish();
for (let name in object) if (inner) use(name);
for (const old of items) use(old);
for (let index = 0; index < items.length; index++) use(index);
type FinalOptional = { disable?(setting: string): unknown };
type FinalPlain = { disable(setting: string): unknown };
type FinalEmpty = { reset() };
type FinalMixed = { value: string; disable?(setting: string): unknown };
interface FinalInterface { disable?(setting: string): unknown }
interface FinalPlainInterface { reset(): void }
interface FinalVoidName { void?(setting: string): void }
const disabled = (adapter as { disable?(setting: string): unknown }).disable?.(setting);
type FinalPattern = { use({name}: Options, [first]: Item[], ...rest: Item[]): Result };
interface ExistingMethods { disable?(setting: string): unknown; reset(): void; }
class AsyncField { public readonly async?: boolean; }
class AsyncRequired { async: boolean; }
class AsyncTypedInitializer { async: boolean = true; }
class AsyncInitializer { async = false; }
class AsyncDecorated { @Field() public async?: boolean; }
class AsyncDecoratedTyped { @Field() async: boolean = true; }
class AsyncDecoratedInitializer { @Field() async = false; }
class AsyncDeclared { declare public async: boolean; }
class ExistingAsyncMethod { async load(value: Item): Item { return value; } }
function plainReturn() { return /plain/; }
function pathReturn() { return /a[}/]b\/c/gi; }
function escapedReturn() { return /\d+$/; }
function equalsReturn() { return /=x/; }
function commentReturn() { return /* before */ /comment/; }
function ratioReturn() { return /plain/ / count / scale; }
function callReturn() { return /plain/.test(value); }
function anchoredReturn() { return /^old$/ / count; }
function templateReturn() { return `outer ${/^nested$/.test(value)} ${`inner ${value}`} end` / count; }
const templateFunction = `${function () { return /^inside[}/]$/.test(value); }}`;
const templateDivision = `${total / count / scale}`;
const operandReturn = function () { return /operand/; };
const divisionAfterReturn = total / count;
