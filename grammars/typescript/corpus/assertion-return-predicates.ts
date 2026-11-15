function assertPluginRegistered(req: MultipartRequest,): asserts req is Required<MultipartRequest> {}
function assertPresent(value: unknown): asserts value {}
function assertSameName(asserts: unknown): asserts asserts is Item {}
function assertComment(value: unknown): asserts /* guard */ value is Item {}
function assertStars(value: unknown): asserts /***/ /* a**b */ value {}
function assertTab(value: unknown): asserts	value is Item {}
function assertBeforeIs(value: unknown): asserts value
is Item {}
function assertNested(value: unknown): asserts value is Required<Box<api.Item[]>> & { state: 'ready'; pair: [Item, number]; } {}
function assertCallable(value: unknown): asserts value is (input: Item) => Box<Item | Other> {}
const assertionExpression = function(value: unknown): asserts value is Item {};
const namedAssertionExpression = function check(value: unknown): asserts value {};
class Assertions {
  require(value: unknown): asserts value is Item {}
  ready(): asserts this is Ready {}
  present(): asserts this {}
  signature(value: unknown): asserts value is Item;
}
const assertionMethods = { require(value: unknown): asserts value is Item {}, present(value: unknown): asserts value {} };
function requireItem(value: unknown): asserts value is Item;
function requireItem(value: unknown): asserts value is Item {}
const assertionArrow = (value: unknown): asserts value is Item => {};
const plainAssertionArrow = (value: unknown): asserts value => {};
const genericAssertionArrow = <T>(value: unknown): asserts value is Box<T> => {};
function isItem(value: unknown): value is Item { return true; }
function isNamed(asserts: unknown): asserts is Item { return true; }
const predicateArrow = (value: unknown): value is Item => true;
let asserts: Item = value;
const { asserts: renamed } = source;
const [asserts] = items;
function asserts(value: Item): Item { return value; }
const namedOrdinary = function asserts(value: Item): Item { return value; };
class asserts { asserts: Item; method(): asserts { return value; } }
interface asserts { asserts: asserts; method(): asserts; }
type asserts<T> = Box<T>;
type AssertNames = asserts<Item> | asserts.Member | api.asserts<Item>;
const ordinaryProperties = { asserts, asserts: value, asserts(value: Item): Item { return value; } };
const ordinaryMember = api.asserts;
function plainReturn(): asserts {}
function genericReturn(): asserts<Item> { return value; }
function qualifiedReturn(): asserts.Member { return value; }
function newlineReturn(): asserts
{}
function commentReturn(): asserts /* guard */ {}
function multilineCommentReturn(): asserts /* guard
end */ {}
function lineCommentReturn(): asserts // guard
{}
const division = asserts / divisor;
const groupedDivision = (asserts / divisor);
const compound = (asserts /= divisor);
const call = asserts(/plain/);
const tagged = asserts`plain`;
const regexAfterKey = { asserts: /plain/ };
const array = [asserts, value];
for (asserts of values) { consume(asserts); }
const nestedTemplate = `${({ asserts: { value: asserts } })}`;
const templateName = `${asserts}`;
const templateFunction = `${function asserts(): asserts { return value; }}`;
