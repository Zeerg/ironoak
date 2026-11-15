const OLD_BLOCK: usize = { let old = 1; old };
fn call_only() { consume({ 2 }); }
fn call_first() { consume({ 3 }, 4); }
fn call_middle() { consume(5, { 6 }, 7); }
fn call_last() { consume(8, { 9 }); }
fn call_trailing() { consume({ 10 }, 11, { 12 },); }
fn call_consecutive() { consume({ 13 }, { 14 },); }
fn call_empty() { consume({}); }
fn call_statements() { consume({ let inner = 15; inner }); }
fn method_call(service: Service) { service.call({ 16 },); }
fn generic_method(service: Service) { service.call::<usize>({ 17 }); }
fn qualified_call() { path::consume({ 18 }); }
fn projection_call() { <Service as Factory>::make({ 19 }); }
fn nested_calls() { consume({ nested({ 20 }) }); }
fn local_untyped() { let plain = { 21 }; }
fn local_typed() { let typed: usize = { 22 }; }
fn local_empty() { let unit = {}; }
fn local_statements() { let scoped = { let seed = 23; seed }; }
fn local_attributed() { #[cfg(feature = "block")] let marked = { 24 }; }
fn typed_attributed() { #[cfg(feature = "block")] let marked_typed: usize = { 25 }; }
fn recursive_local() { let outer = { let inner = { 26 }; inner }; }
fn pattern_local(value: usize) { let (left, right) = { (value, value) }; }
fn normal_context() { let answer = consume({ 27 }); }
fn condition_context() { if consume({ 28 }) {} }
fn condition_array() { if let selected = [{ 29 }] { let _ = selected; } }
fn statement_array() { [{ 30 }, 31, { 32 },]; }
fn normal_array() { let values = [{ 33 }, 34, { 35 },]; }
fn old_closures() { let plain = || { 36 }; let typed = move |value: usize| -> usize { value }; consume(|| { 37 }, { 38 }, |value| { value },); }
fn old_match(value: usize) { match value { 0 => { 39 } _ => { 40 }, } let next = { 41 }; }
fn old_const() { const OLD_LOCAL: usize = { let old_local = 42; old_local }; }
fn old_initializers(flag: bool, value: Option<usize>) { let expression = 43; let conditional = if flag { 44 } else { 45 }; let Some(selected) = value else { return; }; }
fn call_tail() -> usize { consume({ 46 }) }
fn local_control(flag: bool) { let branch = { if flag { 47 } else { 48 } }; }
