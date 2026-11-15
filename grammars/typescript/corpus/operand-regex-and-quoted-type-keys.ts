type Keys = { 'x-y': string; 'z'?: number };
interface Headers { readonly 'x-y'?: string; 'final': number }
type CommaKeys = { "first": string, 'optional'?: number, 'loose', "looseOptional"?, 'last': boolean };
interface ReadonlyKeys { readonly "required": string; readonly 'loose'; readonly "looseOptional"?; }
type FinalOptional = { "tail"?: api.Value };
type ExistingKeys = { old?: string; readonly current: number; final: boolean };
interface ExistingInterface { void?: number, type: string; readonly value?: api.Value; final: number }
const path = /a[}/]b\/c/gi;
const plain = /plain/;
const quantified = /a*b/;
const leadingSpace = / *abc/;
const escaped = /\d+$/;
const grouped = (/plain/);
consume(/path/, /=x/, /^old$/, total / count);
const values = [/x/, /^y$/, total / count];
const options = { pattern: /object/ };
const fallback = ready ? value : /fallback/;
const lazy = () => /arrow/;
const short = item => /single/.test(item);
const nestedPunctuation = (((/nested/)));
const afterBlockComment = /* before */ /block/;
const afterLineComment = // before
    /line/;
consume(/* before */ /=x/, /^y$/, total / count);
const classes = /[a\]\/\\]tail/;
const spacing = /a b\tc/;
const commentText = /a\/\*b\*\/c/;
const flags = /flags/dgimsy;
const unicodeMode = /unicode/u;
const sets = /set[ab]/v;
const unknownFlags = /flags/z;
const numericFlags = /flags/2g;
const identifierFlags = /flags/$flag_Name;
const keywordFlags = /flags/as;
const asserted = /value/ as Pattern;
const membership = /value/ in patterns;
const instance = /value/ instanceof Pattern;
const ratio = total / count / scale;
total / count / scale;
const regexRatio = /x/ /y;
const groupedRatio = (/wrapped/) / count;
const calledRatio = consume(/path/) / scale;
const arrayRatio = [/x/] / scale;
const objectRatio = { pattern: /x/ } / scale;
const numberRatio = 8 / count;
const stringRatio = "value" / count;
const flagRatio = /flags/$x_2 / count;
let division = total;
division /= count;
const templateRatio = `text` / count;
const nestedTemplate = `outer ${/^x$/.test(name)} ${`inner ${name}`} end` / 2;
const templateCalls = consume(`outer ${wrap(/^nested$/, `inner ${value}`)} end`, /root/) / count;
const templateFunction = `${function () { return /^function[}/]$/.test(value); }}`;
const templateDivision = `${total / count / scale}`;
function anchoredReturn(value: string) { return /^return$/.test(value); }
const anchoredRatio = /^old$/ / count;
const anchoredOperand = total / /^divisor$/.test(value);
const ordinaryCalls = consume((total / count), [name, 8 / scale], { old: "value" });
const ordinaryVoid = (void consume(value)) / count;
