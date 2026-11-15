const andResult = source && /[A-Z]/.test(value);
const orResult = source || /a\/[b\]c]/gi.test(value);
const nullishResult = source ?? /=x/;
const chain = left && /first/.test(value) || middle && /second/[key];
const nullishChain = left ?? /first-nullish/ ?? /last/;
source && /statement/.exec(value)[0];
const grouped = (left || /grouped/);
const arrays = [source && /array-and/, source || /array-or/, source ?? /array-nullish/];
const arrow = item => item && /arrow/.test(item);
const objectRoute = ({ pattern: /object/ } || /fallback/);
const assertAnd = asserts && /and/;
const assertOr = asserts || /or/;
const assertNullish = asserts ?? /nullish/;
const commented = source /* && */ && /* goal */ /a b\tc/;
const flags = [source && /flags/dgimsy, source || /unicode/u, source ?? /sets/v, source && /flags/ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_$]; // Flag semantics are not checked.
const mixed = source && /mix/.test(value) / count || total / count / scale;
const anchored = source && /^anchor$/.test(value);
function controls(value: unknown): asserts value { const plain = /operand/; asserts / count; division /= count; return /return/.test(value); }
const templateControl = `${source && /^and$/.test(value)} ${source || /^or$/} ${source ?? /^nullish$/} ${total / count}`;
const nestedTemplate = source || `outer ${`inner ${/^nested$/.test(value)}`}` && /after-template/;
