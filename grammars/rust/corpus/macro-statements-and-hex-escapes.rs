extern crate self as axum_extra;
#[allow(unused)] pub extern crate core as core_alias;
pub(crate) extern crate std;
use crate::{first, second};
macro_rules! crate_path { () => { $crate::call() }; }
#[helper(value = crate::State)] pub(crate) struct Scoped(pub(crate) crate::Type, #[helper] pub(crate) crate::Type);
type ConstPtr = *const u8;
type MutPtr = *mut crate::Type;
type PtrFn = fn() -> *const *mut crate::Type;
type Four = (u8, u16, u32, u64);
type Many = (u8, u16, u32, u64, usize,);
type TupleFn = fn() -> (u8, u16, u32, u64,);
type OldTuples = ((), (u8,), (u8, u16));
fn brace_then_let() { m!{ [token] (1) } let x = 1; }
fn brace_semi() { m!{};; }
fn brace_then_parens() { m!{}(); }
fn brace_then_array() { m!{}[1]; }
fn brace_suffix() { m!{}.method(); }
fn nonbrace() { m!(); m![]; }
fn attributed() { #[allow(unused)] m!{}; #[allow(unused)] m!{} let x = 1; }
fn brace_then_control() { m!{} if true {} }
fn expression_contexts() { let x = m!{} + 1; if m!{} {} }
fn crate_paths(x: crate::Type) { crate::call(x); }
fn hex_escapes() { let bytes = b"\x00\x7f\x80\xfF\xFF"; let text = "\x00\x7f\x7F"; let low = '\x00'; let high = '\x7F'; let byte_low = b'\x00'; let byte_high = b'\xff'; let byte_upper = b'\xFF'; let exact = "\x000"; }
m!{}
