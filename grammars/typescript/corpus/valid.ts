// Type declarations and typed functions.
interface Point { x: number; y: number; }
type Scalar = number | string;
export function add(left: number, right: number = 1): number {
    return left + right;
}
function identity(value: Scalar): Scalar { return value; }
function positive(value: number): boolean { return value > 0; }
function doubled(value: number): number { return value * 2; }
function less(left: number, right: number): boolean { return left < right; }
class Counter {
    value: number;
    increment(amount: number): number { return amount + 1; }
    reset(): number { return 0; }
}
let count: number = 2;
const name: string = "example";
var enabled: boolean = true;
let result = add(count, 3);
let values = [1, 2, 3];
let first = values[0];
let text = name + ":" + result;
let choice: Scalar = identity(text);
let instance = new Counter();
let total = instance.increment(first);
let ok = positive(total) && enabled;
let equal = count === first;
let unequal = count !== result;
let negative = -count;
let inverted = !enabled;
if (ok) { count = count + 1; } else { count = 0; }
if (count > 2) { count = 2; } else if (count < 0) { count = 0; }
while (count < 5) { count++; }
for (let item of values) { result = result + item; }
values[0] = doubled(first);
instance.reset();
identity('escaped \' quote');
/* Comment delimiters: * ** *** / still inside this comment. */
