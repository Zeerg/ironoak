type ErrorRef = &'static (dyn std::error::Error + 'static);
type ErrorFactory = fn() -> Option<&(dyn std::error::Error + 'static)>;
type BareErrorFactory = fn() -> (dyn std::error::Error + 'static);
type Callback = fn(usize, &(dyn std::error::Error + 'static)) -> usize;
type OldUnit = ();
type OldTuple = (usize,);
type OldPair = (usize, bool);
type OldTriple = (usize, bool, String);
fn source(value: &(dyn std::error::Error + 'static)) -> Option<&(dyn std::error::Error + 'static)> { None }
fn attributed(#[cfg(feature = "parameters")] #[allow(unused)] value: usize, #[allow(unused)] other: usize, plain: usize) {}
fn attributed_pattern(#[allow(unused)] (left, right): (usize, usize)) {}
struct Service;
impl Service { fn borrow(#[cfg(feature = "parameters")] #[allow(unused)] &self, #[allow(unused)] value: usize) {} }
impl Service { fn borrowed_mut(#[allow(unused)] &mut self) {} }
impl Service { fn owned(#[allow(unused)] self) {} }
impl Service { fn typed(#[allow(unused)] self: Service) {} }
trait Inspect { fn inspect(#[allow(unused)] &self, #[allow(unused)] value: usize); }
fn local_functions() {
    async fn generic<T>(value: T) { let _ = value; }
    async fn returning<T>(value: T) -> T { value }
    async fn old_where<T>(value: T) where T: Clone { let _ = value; }
    async fn old_return_where<T>(value: T) -> T where T: Clone { value }
    #[allow(unused)] async fn marked<T>(#[allow(unused)] value: T) -> T { value }
    async fn lifetimes<'a, T>(value: &'a T) -> &'a T { value }
    fn old_generic<T>(value: T) -> T { value }
    async fn old_plain(value: usize) -> usize { value }
}
async fn old_top<T>(value: T) -> T { value }
async fn old_top_unit<T>(value: T) { let _ = value; }
