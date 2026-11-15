async function consume(source: Source) {
  for await (const status of source) {}
  for await (let chunk of source) use(chunk);
  for await (var entry of source) { use(entry); }
  for await (const {value: item = 1e3, nested: [first], ...rest} of source) use(item);
  for await (let [head = 2E-3, , {value}, ...tail] of source) use(head);
  for await (var {value} of source) use(value);
  if (outer) for await (const status of source) if (inner) use(status); else other(status); else finish();
  if (outer) for await (let chunk of source) if (inner) use(chunk);
  for await (var entry of source) if (ok) use(entry);
  for await (const status of source) for await (let chunk of status) use(chunk);
  for await (const status of source) for await (var entry of status) if (ok) use(entry);
  while (ready) for await (const status of source) use(status);
  for (const old of source) use(old);
  for (let {value} in source) use(value);
  for (var [entry] of source) use(entry);
  for (entry of source) use(entry);
  for (let index = 0; index < source.length; index++) use(index);
  for (index = 0; index < source.length; index++) use(index);
  return 123e-5;
}
function syntaxOnly(source: Source) { for await (const status of source) {} }
const measured = 123e-5;
const upper = 1.25E+2;
const zero = 0e0;
const exponentSeparator = 1e1_0;
const signedSeparator = 1E+1_0;
const fractionExponent = 1.25e-1_0;
const mantissaSeparator = 1_000e2;
const oldRejected = 1e3;
123e-5;
1_000;
const groupedExponent = (2E+4);
const groupedInteger = (42);
const arrayNumbers = [3e2, 4E-2, 5_000e+1_0, 6, 7.25, 8_000, 0xA_B];
type DecimalLiteral = 9e3;
type NegativeLiteral = -1.25E+2;
type IntegerLiteral = 42;
type DecimalMembers = { amount: 1e3; ordinary: 42; pair: [2E-2, 3]; };
const arithmetic = 1e2+3E-1*4e+2;
const spacedIn = 1e2 in source;
const spacedInstanceof = 1e2 instanceof Number;
const exponentProperty = 1e2.toString();
const decimalProperty = 1.25.toString();
const integerProperty = 1_000 .toString();
const hexProperty = 0xFF.toString();
const oldNumbers = [0, 42, 1_000, 12.5, 0x1e2, 0XCA_FE];
const regexNumber = /123e-5/.test("123e-5") ? 1e2 : 2;
const regexAfterNumber = combine(1e2, /3E+4/);
const templateNumber = `ordinary:${42}; exponent:${1e2}; nested:${`value:${2E-3}`}`;
const templatesInArray = [3e2, `value:${4E+5}`, /^5e6$/];
const exponentArrow = () => 7e8;
const groupedArray = ([8E-9, 10]);
