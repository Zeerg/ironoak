pub trait Receiver<'a> {
    fn shared(&'a self);
    fn exclusive(&'a mut self);
    fn plain(&self) { let _slot; }
    fn typed(&mut self) { let pending: usize; }
    fn returned(&self) -> usize { 1 }
    fn where_only(&self) where Self: Sized {}
    fn generic<T>(value: T) { let _ = value; }
    fn generic_return<T>(value: T) -> T { value }
    fn generic_where<T>(value: T) where T: Clone {}
    fn generic_return_where<T>(value: T) -> T where T: Clone { value }
    #[inline] fn marked(&'a self) {}
    fn boxed(mut self: Pin<&mut Self>) { let _ = self; }
    async fn async_default(&self) {}
}
trait Signature { fn method<T>() where T: Clone; }
trait Limit { fn method() -> usize where Self: Sized { 1 } }

pub fn old_bindings(value: usize) {
    let mut delayed;
    let (left, right): (usize, usize);
    let initialized = value;
    let typed: usize = value as usize;
    let Ok(()) = result else { return; };
    let _ = (left, right, initialized, typed);
}

fn nested_patterns(value: Value) {
    match value {
        (Trait::FromRequest, true) => (),
        (false, None) => (),
        (1, "route", 'x', b"ok", b'x') => (),
        Some((true, false)) => (),
        A | B => (),
        0 => (), "old" => (), 'o' => (),
        b"old" => (), b'o' => (), true => (), false => (),
        _ => (),
    }
}
