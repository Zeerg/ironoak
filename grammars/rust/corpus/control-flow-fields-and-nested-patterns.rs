fn nested_matches(value: Value) {
    match value { Some("StatusCode" | "Response") => (), Some("Parts") | None => () }
    match value { (A | B,) => (), (true | false,) => (), _ => () }
    match value { ReadHeaderFailed(A | B) => (), Packet { status: A | B, .. } => (), _ => () }
}
fn nested_bindings(value: Value) {
    let Some(|1 | 2 | 3) = value else { return; };
    let (A | B, true | false,) = value;
    let [1 | 2, |3 | 4,] = value;
    let Packet { status: |1 | 2, .. } = value;
    let Pair(head, A | B, tail) = value;
    if let Some(A | B) = value {} while let Some(|A | B) = value { break; }
}
fn pattern_precedence(value: Value) {
    match value { Some(mut a | b) => (), Some(a @ 1 | b @ 2) => (), Some(&1 | &2) => (), Some(ref a | ref mut b) => (), Some(|1) => (), _ => () }
}
fn field_values(flag: bool, other: bool, value: Value) {
    let item = Packet { status: if flag { 1 } else if other { 2 } else { 3 }, plain: 4, ..base };
    let nested = Packet { status: if let Some(A | B) = value { 5 } else { 6 } };
    let convert = |err| Packet { status: if flag { Missing } else { Error(err) }, plain };
}
fn qualified(value: Value) {
    let any = <dyn std::any::Any>::downcast_ref::<u8>(&value);
    let plain = <Value>::new();
    let old = <Value as Trait>::build();
    consume(<Value>::new());
}
