switch (value) {}
switch (value) { case 1: break; default: delete client.value; }
switch (value) { case 1: case 2: work(); default: case 3: }
switch (value) { default: first(); default: second(); case 1: break; }
break;
if (ready) switch (value) { case 1: if (inner) first(); else second(); } else fallback();
switch (value) { case 1: if (ready) while (running) if (inner) first(); else second(); default: break; }
while (running) switch (value) { case 1: break; }
for (const item of items) switch (item) { case 1: continueWork(); break; }
switch (value) { case 1: const local = value; { work(); } switch (local) { default: break; } }
switch (value) { case ready ? left : right: work(); }
switch (value) { case /^plain/.test(text): break; }
delete client.value;
delete value;
delete (left + right);
delete client?.value;
const removed = delete client.value;
const groupedDelete = (delete client.value);
const nestedDelete = delete delete value;
const negatedDelete = !delete client.value;
const deleteMath = delete client.value + count;
const deleteAssertion = delete client.value as Result;
const deleteChoice = ready ? delete client.value : delete other.value;
consume(delete client.value, (delete other.value));
function remove(): boolean { return delete client.value; }
const remover = () => delete client.value;
if (ready) delete client.value; else delete other.value;
const deletes = [value, delete client.value, (delete other.value)];
const deleteAfterOperand = delete client.value / count;
const keywordKeys = { switch: value, case: value, default: value, break: value, delete: value };
client.switch; client.case; client.default; client.break; client.delete;
client?.switch; client?.case; client?.default; client?.break; client?.delete;
interface KeywordMembers { switch: Item; case?: Item; readonly default: Item; break(): Item; delete?(): Item; }
interface FinalKeywordMember { delete?: Item }
class KeywordFields { switch: Item; case?: Item; default = value; break!: Item; delete: Item = value; }
class KeywordMethods { switch() {} case() {} default() {} break() {} delete() {} }
class DeleteMembers { declare delete: Item; }
class DeleteSignature { delete(): Item; }
class DeleteGenericSignature { delete<T>(item: T): T; }
class DeleteAsyncMethod { async delete(): Promise<Item> { return value; } }
class DeleteGenericMethod { delete<T>(item: T): T { return item; } }
class DeleteDecoratedField { @decorate public delete: Item; }
class DeleteDecoratedMethod { @decorate public delete(): Item { return value; } }
const { delete: renamed, default: fallbackValue = fallback } = source;
const keywordConstructor = new api.delete();
type KeywordTypeMember = api.delete;
const keywordAssertion = value as api.delete;
String.raw`plain\ntext`;
tag`a${value / count}b` / count;
const tagged = tag`x`;
const taggedDivision = tag`x` / count;
const substituted = tag`a${value / count}b` / count;
const taggedCall = tag`x`(argument);
const taggedMember = tag`x`.length;
const taggedChain = tag`x``y`;
const numericTag = 1`x`;
const groupedTag = (left + right)`x`;
const nonNullTag = tag!`x`;
const groupedUpdateTag = (value++)`x`;
const groupedTagged = (tag`x`);
const nestedGroupedTagged = ((tag`x`));
const taggedArray = [value, tag`x`, (tag`y`)];
const taggedArrow = () => tag`x`;
function render() { return tag`x`; }
consume(tag`x`, (tag`y`));
if (ready) tag`x`; else tag`y`;
const nestedTemplates = tag`a${inner`b${value / count}c`}d` / count;
const templateObject = tag`a${{ value: value }.value}b`;
const templateFunction = tag`a${function () { return value / count; }()}b`;
const optionalPropertyTag = client?.tag`x`;
const optionalCallTag = client?.()`x`;
const optionalIndexTag = client?.[key]`x`;
const tagAfterOperand = consume(tag`x` / count, delete client.value / count);
