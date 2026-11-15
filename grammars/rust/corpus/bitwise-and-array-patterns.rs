trait Source {
    fn value() -> usize;
}

struct Record {
    field: usize,
}

impl Source for Record {
    fn value() -> usize { 3 }
}

type Fixed = [usize; 3];
type Nested = [[usize; 2]; 3];
type Factory = fn() -> [usize; 3];
type CharPair = [char; 2];

fn make_array() -> [usize; 3] {
    [1, 2, 3]
}

fn bitwise(left: u8, middle: u8, right: u8, expected: u8) -> bool {
    let grouped = left + 1 & middle * 2 ^ right | 1 == expected;
    left + 1 & middle * 2 ^ right | 1 == expected;
    if left + 1 & middle * 2 ^ right | 1 == expected {
        let _ = grouped;
    }
    let associated = left & middle & right ^ left ^ middle | right | left;
    let _ = associated;
    grouped
}

struct Flags(u8);

impl Flags {
    fn bits(self) -> u8 { self.0 }

    fn contains(self, other: Self) -> bool {
        self.bits() & other.bits() == other.bits()
    }

    fn insert(&mut self, other: Self) {
        self.0 |= other.bits();
    }

    fn remove(&mut self, other: Self) {
        self.0 &= !other.bits();
    }
}

fn assignments(mut bits: u8, mask: u8) {
    bits |= mask;
    bits &= !mask;
    bits ^= mask;
    let _ = bits |= mask;
    let _ = bits &= !mask;
    let _ = bits ^= mask;
    if bits |= mask {}
    if bits &= !mask {}
    if bits ^= mask {}
}

fn tuple_loops() {
    for (timeout, req) in [(0, ""), (30, "GET")] { let _ = (timeout, req); }
    for ((left, right), value) in [((1, 2), 3)] { let _ = (left, right, value); }
    for index in 0..3 { let _ = index; }
}

fn arrays(values: [usize; 3], pairs: [(usize, usize); 3]) -> [usize; 3] {
    let [a, b, c]: [usize; 3] = values;
    let [first, second, third,] = values;
    let [(_, left), (_, middle), (_, right)]: [(usize, usize); 3] = pairs;
    let [[nested,],] = [[1]];
    let factory: fn() -> [usize; 3] = make_array;
    let _ = (first, second, third, left, middle, right, nested, factory);
    [a, b, c]
}

fn old_ranges(values: &[u8], start: usize) -> &[u8] {
    let full = ..;
    let bounded = start..start + 1;
    let inclusive = start..=start + 2;
    let projected = 0.. <Record as Source>::value();
    let compared = <Record as Source>::value() < 4;
    let _ = (full, bounded, inclusive, projected, compared);
    &values[start..]
}

fn prefix_ranges(values: &[u8], end: usize) -> &[u8] {
    let prefix = ..end + 1;
    ..end + 1;
    if let selected = ..end + 1 { let _ = selected; }
    let projected = .. <Record as Source>::value();
    let _ = (prefix, projected);
    &values[..end]
}

fn old_match_boundary(value: usize) -> usize {
    match value { _ => () }
    (value)
}

fn match_suffix(value: Record) -> usize {
    match value { record => record }.field & 3 ^ 1 | 2
}

fn old_match_operand(value: usize) -> usize {
    let result = match value { _ => value } + 1;
    result
}
