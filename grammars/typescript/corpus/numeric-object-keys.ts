const integer = { 1: first };
const decimal = { 1.5: second };
const exponent = { 1e2: third };
const hex = { 0x2A: fourth };
const separated = { 1_000: thousand };
const many = { 2: left, 3: middle, 4: right, };
const shorthandFirst = { seed, 5: result, tail };
const stringFirst = { "label": title, 6: amount };
const identifierFirst = { label: title, 7: amount };
const nested = { 8: { 9: inner }, outer: { 10: deep } };
const computed = { [key]: value, 11: count };
const accessors = { get value() { return state; }, 12: state, set value(next) { state = next; } };
function create() { return { 13: result }; }
const entries = [{ 14: first }, { 15: second },];
consume({ 16: argument }, config);
const arrow = item => ({ 17: item });
if (({ 18: ready })) { target = { 19: ready }; }
const operated = { 20: count + 1 * scale, 21: !enabled };
const shorthand = { seed, tail, };
const methods = { method() { return value; }, 22: value };
