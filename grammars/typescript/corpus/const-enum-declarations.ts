export const enum Status { OFF = "off", ON = "on", }
const enum Empty {}
const enum Numeric { A, B = 2, C = A + 1 }
const enum Contextual { type = 1, of = 2, from = 3 }
const enum Quoted { "ready" = "go", 'not-ready' = 'wait' }
export const enum ExportEmpty {}
const enum Single { Only }
const enum Trailing { First, Second, }
const enum Arithmetic { Value = 1 + 2 * 3 - 4 / 2 }
const enum Unary { Negative = -1, Positive = +2, Inverted = !false }
const enum Grouped { Value = (1 + 2) * 3 }
const enum Conditional { Value = enabled ? first : second }
const enum Called { Value = lookup("key", 2) }
const enum Access { Value = api.value, Indexed = values[0] }
const enum Typed { Value = value as Box<List<Item[]>> }
export /* route */ const /* modifier */ enum /* name */ Commented { /* member */ A /* value */ = /* init */ 1, /* tail */ }
const enum NumericNames { "0" = 0, "1" = 1 }
enum Ordinary { A, B = 2, }
const ordinary = 7;
export const exported = "unchanged";
