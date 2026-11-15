const direct = value satisfies Item;
const repeated = value satisfies First satisfies Second;
const asserted = value as const satisfies Record<RequestMethod, keyof HttpServer>;
const after = value satisfies Item as Other;
const mixed = value as First satisfies Second as Third satisfies Fourth;
const tuple = value as [A] satisfies Shape;
const array = ['log', 'warn'] as const satisfies string[];
const union = value satisfies A | B & C;
const conditionalType = value satisfies T extends U ? X : Y;
const conditionalValue = value satisfies Item ? yes : no;
const callable = value satisfies (arg: Input) => Output | Other;
const shape = value satisfies { field: Item; };
const keys = value satisfies keyof T[P][];
const query = value satisfies typeof api.source;
const grouped = (value satisfies Item);
const elements = [value satisfies Item, value as const satisfies Other];
const template = `${value satisfies Item}:${value as const satisfies string}`;
const assertionMode = asserts satisfies Item;
const satisfies = value;
type satisfies = Item;
const namedType: satisfies = satisfies;
function satisfies(satisfies: satisfies): satisfies { return satisfies satisfies satisfies; }
class satisfies { satisfies: satisfies; satisfies(): satisfies { return this.satisfies; } }
const properties = { satisfies, satisfies: value, satisfies() { return value; } };
const qualified: api.satisfies = api.satisfies;
const sameName = value satisfies satisfies;
const namedQuery = value satisfies typeof satisfies;
const namedKeys = value satisfies keyof satisfies;
value as const satisfies Item;
value as First satisfies Second as Third satisfies Fourth;
const old = value as First as Second;
value as First as Second;
const arithmetic = (value satisfies Item) + next;
const typeName = type satisfies Item;
function check(satisfies: unknown): asserts satisfies {}
function checkType(satisfies: unknown): asserts satisfies is Item {}
