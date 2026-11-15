
pub unsafe trait Trait {}

unsafe impl Trait for dyn (::std::any::Any) + Send { }

