#[rustversion::since(1.80)]
trait Route {
    fn with_return(self) -> Self where Self: Sized;
    fn without_return(&self) where Self: Sized;
    fn generic<T>(self, value: T) -> Self where Self: Sized, T: Clone;
    fn plain(&self) -> usize;
}

fn framework_casts(file_content: Vec<u8>, index: usize, idx: usize) -> u64 {
    let size = file_content.len() as u64;
    let converted = index as u32;
    let inferred: usize = idx as _;
    let chain = -index as i64 as u64 * 2 + size;
    let grouped = -(index as i64);
    let right = size * index as u64;
    let less = (index as u64) < size;
    if index as u64 > 0 { let _ = converted; }
    index as u64 * 2;
    match index { _ => () }
    match index { _ => Record { field: index } }.field as u64;
    let operand = match index { _ => index } as u64 + size;
    let _ = (inferred, chain, grouped, right, less, operand);
    size
}

fn old_forms((left, right): (usize, usize), values: [usize; 2], input: Parser) {
    let [first, second] = values;
    let Ok(()) = result;
    let callback: fn() -> Token![,] = factory;
    let comma = input.parse::<Token![,]>();
    let projected: <Record as Source>::Item = value;
    let _ = left & right ^ first | second;
    match value { A | B => (), _ => () }
    let _ = (callback, comma, projected);
}
