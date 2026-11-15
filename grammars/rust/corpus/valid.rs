pub struct Point {
    x: i32,
    y: i32,
}

pub enum Direction {
    North,
    South,
    East,
    West,
}

pub type Count = i32;

const LIMIT: i32 = 100;

fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn subtract(a: i32, b: i32) -> i32 {
    a - b
}
fn multiply(a: i32, b: i32) -> i32 {
    a * b
}
fn divide(a: i32, b: i32) -> i32 {
    a / b
}
fn remainder(a: i32, b: i32) -> i32 {
    a % b
}
fn compare(a: i32, b: i32) -> bool {
    a >= b
}
fn equal(a: i32, b: i32) -> bool {
    a == b
}
fn not_equal(a: i32, b: i32) -> bool {
    a != b
}
fn logic(a: bool, b: bool) -> bool {
    a && !b || b
}
fn references(value: &i32) -> i32 {
    *value
}
fn mutable_reference(value: &mut i32) {
    *value = *value + 1;
}
fn locals() -> i32 {
    let mut total: i32 = 1;
    total += 2;
    total
}
fn call() -> i32 {
    add(2, 3)
}
fn field(point: Point) -> i32 {
    point.x
}
fn index(values: &[i32]) -> i32 {
    values[0]
}
fn branch(value: i32) -> i32 {
    if value > 0 { value } else { 0 }
}
fn nested_branch(value: i32) -> i32 {
    if value > 1 {
        value
    } else if value == 1 {
        1
    } else {
        0
    }
}
fn while_loop(value: i32) -> i32 {
    while value > 0 {
        value = value - 1;
    }
    value
}
fn for_loop() {
    for item in 0..10 {
        let copy = item;
    }
}
fn infinite_loop() {
    loop {
        break;
    }
}
fn continue_loop() {
    loop {
        continue;
    }
}
fn early_return(value: i32) -> i32 {
    if value < 0 {
        return 0;
    }
    value
}
fn strings() -> &str {
    "hello\nworld"
}
fn booleans() -> bool {
    true
}
fn float_value() -> f64 {
    3.25
}
fn character() -> char {
    'x'
}

impl Point {
    pub fn identity(point: Point) -> Point {
        point
    }
}
