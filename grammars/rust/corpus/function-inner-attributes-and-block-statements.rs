#![allow(unused)] # ![allow(unused)] #/*gap*/![allow(unused)] fn old_inner_attributes() {}
pub fn plain(value: usize) -> usize { #![allow(unused)] #![allow(clippy::unreachable)] let copy = value; copy }
async fn async_return() -> usize { #![allow(unused)] 1 }
fn unit() { #![allow(unused)] }
fn return_where() -> usize where usize: Copy { #![allow(unused)] 2 }
fn generic_where<T>() where T: Copy { #![allow(unused)] }
async fn async_return_where() -> usize where usize: Copy { #![allow(unused)] 3 }
async fn async_generic_return_where<T>() -> usize where T: Copy { #![allow(unused)] 4 }
async fn async_generic_where<T>() where T: Copy { #![allow(unused)] }
async fn async_unit() { #![allow(unused)] }
fn unit_where() where usize: Copy { #![allow(unused)] }
fn generic_return<T>() -> usize { #![allow(unused)] 5 }
fn generic_unit<T>() { #![allow(unused)] }
async fn async_generic_return<T>() -> usize { #![allow(unused)] 6 }
async fn async_generic_unit<T>() { #![allow(unused)] }
fn generic_return_where<T>() -> usize where T: Copy { #![allow(unused)] 7 }
struct Service;
impl Service { fn poll_frame(&mut self) -> usize { #![allow(clippy::unreachable)] 8 } }
trait Inspect { fn inspect(&self) { #![allow(unused)] } }
const fn constant() -> usize { #![allow(unused)] 9 }
const fn constant_unit() { #![allow(unused)] }
fn local_functions() {
    fn local_unit() { #![allow(unused)] }
    fn local_where() where usize: Copy { #![allow(unused)] }
    async fn local_async() { #![allow(unused)] }
    async fn local_async_return() -> usize { #![allow(unused)] 10 }
    async fn local_async_where() where usize: Copy { #![allow(unused)] }
    fn local_return() -> usize { #![allow(unused)] 11 }
    fn local_generic<T>() { #![allow(unused)] }
    fn local_generic_return<T>() -> usize { #![allow(unused)] 12 }
    fn local_generic_where<T>() where T: Copy { #![allow(unused)] }
    fn local_generic_return_where<T>() -> usize where T: Copy { #![allow(unused)] 13 }
    async fn local_async_generic<T>() { #![allow(unused)] }
    async fn local_async_generic_return<T>() -> usize { #![allow(unused)] 14 }
    async fn local_async_generic_where<T>() where T: Copy { #![allow(unused)] }
    #[allow(unused)] async fn local_async_generic_return_where<T>(value: T) -> T where T: Copy { #![allow(unused)] #![allow(clippy::unreachable)] value }
    const fn local_constant() -> usize { #![allow(unused)] 15 }
}
fn bare_before_local() { { let seed = 20; seed } let next = 21; }
fn bare_before_control(flag: bool) { { 22 } if flag {} }
fn bare_before_tail() -> usize { { 23 } 24 }
fn bare_before_call(value: usize) { { 25 } (value); }
fn bare_before_array(value: usize) { { 26 } [value]; }
fn attributed_before_local() { #[cfg(feature = "block")] { let seed = 27; seed } let next = 28; }
fn attributed_before_control(flag: bool) { #[allow(unused)] { 29 } while flag {} }
fn attributed_before_tail() -> usize { #[allow(unused)] #[cfg(feature = "block")] { 30 } 31 }
fn attributed_before_call(value: usize) { #[allow(unused)] { 32 } (value); }
fn attributed_before_array(value: usize) { #[allow(unused)] { 33 } [value]; }
fn after_control(flag: bool) -> usize { if flag {} { 34 } #[allow(unused)] { 35 } let next = 36; next }
fn nested_statements() { { { 37 } let _ = 38; } let _ = 39; }
fn old_contexts() { let closure = || { 40 }; let block_value = { 41 }; consume({ 42 }); const VALUE: usize = { 43 }; match block_value { _ => { 44 } } }
