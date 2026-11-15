struct Record {
    field: usize,
}

struct Collection {
    values: Vec<usize>,
}

impl Record {
    fn method(self) -> Self {
        self
    }

    fn choose<T>(self, value: T) -> Self {
        let _ = value;
        self
    }

    fn callback(self) -> fn(usize) -> usize {
        identity
    }
}

fn identity(value: usize) -> usize {
    value
}

fn result(value: usize) -> Result<usize, ()> {
    Ok(value)
}

fn final_match(value: usize) -> usize {
    match value { _ => value }
}

fn semicolon_matches(value: usize) {
    match value { _ => () };
    #[cfg(all())] match value { _ => () };
}

fn attributed_matches(value: usize) -> usize {
    #[cfg(all())] match value { _ => () }
    #[cfg(all())] match value { _ => value }
}

fn match_then_binding(value: usize) -> usize {
    match value { _ => () }
    let result = value;
    result
}

fn match_then_call(value: usize) -> usize {
    match value { _ => () }
    identity(value)
}

fn match_then_return(value: usize) -> usize {
    match value { _ => () }
    return value;
}

fn match_then_match(value: usize) -> usize {
    match value { _ => () }
    match value { _ => () }
    match value { _ => value }
}

fn match_and_control(value: usize) -> usize {
    if value > 0 {}
    match value { _ => () }
    if value > 0 {}
    while false {}
    for index in 0..value {
        let _ = index;
        break;
    }
    loop { break; }
    value
}

fn match_then_group(value: usize) -> usize {
    match value { _ => () }
    (value)
}

fn match_then_array(value: usize) {
    match value { _ => () }
    [value];
}

fn match_then_prefix(value: usize) {
    let borrowed = &value;
    match value { _ => () }
    -1;
    match value { _ => () }
    *borrowed;
    match value { _ => () }
    &value;
}

fn field_tail(value: usize) -> usize {
    match value { _ => Record { field: value } }.field + 1
}

fn tuple_field_tail(value: usize) -> usize {
    match value { _ => (value,) }.0
}

fn method_tail(value: usize) -> usize {
    match value { _ => Record { field: value } }.method().field
}

fn generic_method_tail(value: usize) -> usize {
    match value { _ => Record { field: value } }.choose::<usize>(value).method().field
}

fn call_tail(value: usize) -> usize {
    match value { _ => Record { field: value } }.callback()(value)
}

fn index_tail(value: usize) -> usize {
    match value { _ => Collection { values: vec![value] } }.values[0]
}

fn suffixed_statement(value: usize) -> usize {
    match value { _ => Record { field: value } }.field;
    let next = value;
    next
}

fn question_statement(value: usize) -> Result<usize, ()> {
    match value { _ => result(value) }?;
    Ok(value)
}

fn question_field_chain(value: usize) -> Result<usize, ()> {
    match value { _ => Ok::<Record, ()>(Record { field: value }) }?.method().field;
    match value { _ => Ok::<(usize,), ()>((value,)) }?.0;
    Ok(value)
}

async fn await_tail(value: usize) -> usize {
    match value { _ => async move { value } }.await
}

async fn await_question_chain(value: usize) -> Result<usize, ()> {
    match value { _ => async move { result(value) } }.await?;
    Ok(value)
}

fn attributed_statements(value: usize) -> usize {
    let record = Record { field: value };
    #[cfg(all())] record.method();
    #[cfg(all())] identity(value);
    #[cfg(all())] return value;
}

fn attributed_unit_return() {
    #[cfg(all())] return;
}

fn attributed_tail(value: usize) -> usize {
    #[cfg(all())] value + 1
}

fn full_expression_contexts(value: usize) -> usize {
    let mut total = match value { _ => value } + 1;
    total = match value { _ => value } + 2;
    total += match value { _ => value } * 2;
    let argument = identity(match value { _ => value } + 3);
    let closure = || match value { _ => value } + 4;
    || match value { _ => value } + 5;
    let grouped = (match value { _ => value } + 6);
    let _range = value..match value { _ => value };
    let _inclusive = value..=match value { _ => value };
    let _comparison = value < match value { _ => value };
    let _or = false || match value { _ => true };
    let _and = true && match value { _ => false };
    let _negated = -match value { _ => 1 };
    total + argument + closure() + grouped
}

fn grouped_match_tail(value: usize) -> usize {
    (match value { _ => value }) + 1
}
