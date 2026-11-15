trait Decode {
    fn decode(text: &str) -> usize;
}

impl Decode for &str {
    fn decode(text: &str) -> usize {
        text.len()
    }
}

trait Source {
    type Output;
}

struct Record {
    field: usize,
}

impl Source for Record {
    type Output = usize;
}

type Projected = <Record as Source>::Output;
type Triple = (usize, bool, String);
type TrailingTriple = (usize, bool, String,);
type Pair = (usize, bool);
type Single = (usize,);
type TripleFactory = fn() -> (usize, bool, String);
type TrailingTripleFactory = fn() -> (usize, bool, String,);

const OLD_COUNT: usize = 3_000_000;
const FLAG: u8 = 0b0001;
const SEPARATED_FLAG: u8 = 0b_10__01_;
const EMPTY: () = {};
const COUNT: usize = { let value = 2; value };
const SETUP: () = { struct Local; impl Local { fn marker() -> usize { 1 } } };

fn ranges(values: &[u8]) -> &[u8] {
    let all = ..;
    ..;
    if let selected = .. {
        let _ = selected;
    }
    let bytes = &b"payload"[..];
    values[..];
    let _ = (all, bytes);
    &values[..]
}

fn projections(text: &str) -> usize {
    let decoder = <&str as Decode>::decode;
    <&str as Decode>::decode;
    let normal = <&str as Decode>::decode(text);
    if let selected = <&str as Decode>::decode {
        let _ = selected;
    }
    if <&str as Decode>::decode(text) > 0 {
        <&str as Decode>::decode(text);
    }
    let _ = decoder;
    normal
}

fn deserialize(text: &str) -> Result<usize, ()> {
    let value = <&str as serde::Deserialize>::deserialize(text)?;
    Ok(value)
}

fn nested_projection<T>(worker: &mut Worker<T>, request: Request<Vec<u8>>) {
    <Worker<T> as Service<Request<Vec<u8>>>>::poll_ready(worker, request);
}

fn projection_range_end() {
    let projected = 0.. <Record as Source>::end;
    let compared = <Record as Source>::end < 4;
    0.. <Record as Source>::end;
    let _ = (projected, compared);
}

fn local_items(value: usize) -> (usize, bool, String) {
    struct Local;
    #[cfg(all())] impl Source for Local { type Output = usize; }
    #[allow(dead_code)] #[inline] fn nested<T>(value: T) -> T where T: Clone { value }
    #[cfg(all())] async fn nested_async<T>(value: T) -> T where T: Clone { value }
    #[cfg(all())] const LOCAL: usize = { let next = 3; next };
    const OLD_LOCAL: usize = 4;
    let _ = (LOCAL, OLD_LOCAL);
    (nested(value), true, String::new())
}

fn old_open_ranges(values: &[u8], start: usize) -> &[u8] {
    let bounded = start..start + 1;
    let inclusive = start..=start + 2;
    let _ = (bounded, inclusive);
    &values[start..]
}

fn old_match_boundary(value: usize) -> usize {
    match value { _ => () }
    (value)
}

fn old_match_suffix(value: Record) -> usize {
    match value { record => record }.field + 1
}

fn old_full_expression(value: usize) -> usize {
    let total = match value { _ => value } + 1;
    total
}
