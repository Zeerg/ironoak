#![allow(dead_code)]
#![doc = include_str!("framework.rs")]

macro_rules! route_method {
    ($(#[$meta:meta])* $name:ident, $method:ident) => {
        $(#[$meta])*
        fn $name() { let _ = $method; }
    };
}

const fn empty_response() -> Option<()> {
    None
}

trait ExecutorFixture {
    fn execute<Fut>(&self, future: Fut) -> Option<Fut>
    where
        Fut: Future,
        Fut::Output: Clone;
}

async fn block_async_response(_: i32) -> Option<()> {
    None
}

use axum::Router as WebRouter;
use axum::routing::get;
use core::marker::*;
use core::pin::Pin;

#[cfg(feature = "json")]
mod routes {
    use crate::routing::{get, *};
    use crate::state::AppState;

    #[derive(Clone)]
    pub(crate) struct Health {
        pub status: i32,
    }

    pub(crate) type HealthResult = Result<Option<Health>, ()>;
    type HealthParts = (Health, i32);

    pub struct Response<T: Clone>(pub T, pub i32);
    pub struct Empty;
    pub struct Pair(T, i32);
    pub struct Cache<T>;
    pub struct Defaulted<T = ()> {
        #[doc = "stored value"]
        pub value: T,
    }
    #[typed_path("/health")]
    pub struct Restricted(pub(crate) Arc<str>);
    pub struct Annotated(#[doc = "stored value"] pub i32);
    pub struct Bounded<T>
    where
        T: Clone,
    {
        pub value: T,
    }
    pub trait Convert<T> {
        type Output;
        fn convert(value: T) -> Self;
    }

    pub trait Sendable: Clone + Send {
        type Item: Clone;
    }

    pub trait ResponseBody {
        type Data;
    }

    pub fn body<T: Clone>(value: T) -> impl ResponseBody<Data = T> {
        value
    }

    pub type StaticHealth = HealthRef<'static>;
    pub struct HealthRef<'a> {
        pub value: &'a str,
    }

    pub trait HealthCheck {
        #[inline]
        fn check(&self) -> bool;
    }

    pub trait PinnedCheck {
        fn check_pinned(self: Pin<&mut Self>) -> bool;
        fn check_value<T: Clone>(value: T) -> bool;
    }

    impl HealthCheck for Health
    where
        Health: Clone,
    {
        fn check(&mut self) -> bool {
            true
        }
    }

    pub struct Plain
    where
        Health: Clone,
    {
        pub value: Health,
    }

    impl<T> Convert<T> for Response<T>
    where
        T: Clone,
    {
        fn convert(value: T) -> Self {
            value
        }
    }
    impl<T> From<T> for Response<T> where T: Clone {}
    impl<T> Response<T> {}
    pub enum Outcome<'a, T: Clone> {
        #[deprecated]
        Value(&'a T),
        Pair(T, i32),
        Named {
            code: i32,
        },
    }

    pub fn echo<T: Clone>(value: T) -> T {
        value
    }

    pub async fn echo_async<T: Clone>(value: T) -> T {
        value
    }

    pub fn accepts_for_all<F>(callback: F)
    where
        F: for<'a> Fn(&'a str) -> &'a str,
    {
        callback("ready");
    }

    pub fn boxed_error() -> Box<dyn StdError + Send + Sync> {
        make_error()
    }

    pub fn serves_for_all<L, S>()
    where
        S: for<'a> Service<IncomingStream<'a, L>, Error = Infallible, Response = S>,
    {
    }

    pub fn bounded<T>(value: T) -> T
    where
        T: Clone,
    {
        value
    }

    fn ordinary()
    where
        Health: Clone,
    {
    }

    fn local_items() {
        use crate::state::LocalState;
        struct LocalResponse {
            status: i32,
        }
        fn local_handler(value: i32) -> i32 {
            value
        }
        fn local_clone<T>(value: T) -> T
        where
            T: Clone,
        {
            value.clone()
        }
        async fn local_async<T>(value: T) -> T
        where
            T: Clone,
        {
            value.clone()
        }
        fn local_where(value: i32)
        where
            Health: Clone,
        {
            inspect(value);
        }
        async fn local_async_plain() {
            inspect(200);
        }
        async fn local_async_where()
        where
            Health: Clone,
        {
            inspect(200);
        }
        let response = LocalResponse {
            status: local_handler(local_clone(200)),
        };
        let state = LocalState;
        inspect((response, state));
    }

    fn transform<F: FnMut(i32) -> i32>(callback: F, pointer: fn(i32) -> i32) {
        let pair = (callback(1), pointer(2));
        let first = pair.0;
        let singleton = (1,);
        notify!(pair, singleton, async { load_status().await });
    }

    fn borrowed<T>(value: &impl Clone, mutable: &mut impl Clone)
    where
        T::Item: Clone,
    {
    }

    pub fn self_type<T>(value: T) -> Self {
        value
    }

    pub fn unit() -> () {
        #[allow(unused_variables)]
        let empty = ();
        empty
    }

    pub fn fetch<T>(extensions: Extensions) -> T
    where
        T: Clone,
    {
        extensions.get::<T>()
    }

    pub async fn health() -> i32 {
        let ready = || true;
        let message = |_| format!("status {x}");
        let (mut sender, mut receiver) = channel();
        let combine = move |left: i32, right: i32| left + right;
        let response = load_status().await;
        let pending = async { load_status().await };
        let pending_move = async move { load_status().await };
        response
    }

    fn unpack_pair((item, status): (Health, i32)) -> i32 {
        inspect(item);
        status
    }

    async fn load_status() -> i32 {
        200
    }

    fn states(ready: bool, values: Vec<Health>) -> Health {
        let status = 200;
        let first = Health { status };
        let second = Health {
            status: 201,
            ..first
        };
        let third = crate::state::AppState {
            health: Health { status: 202 },
        };
        if ready {
            inspect(Health { status: 203 });
        }
        if (Health { status: 204 }).status == 204 {
            inspect(second);
        }
        while ready {
            inspect(Health { status });
        }
        for value in values {
            inspect(value);
        }
        for value in build(Health { status: 205 }) {
            inspect(value);
        }
        Health { ..second }
    }

    fn unpack((health, (mut code,)): (Health, (i32,))) -> i32 {
        let (nested, nested_code) = (health, code);
        let (found,) = lookup(nested) else {
            return code;
        };
        if let (item, status) = find(found) {
            inspect(item);
            code = status;
        }
        while let (item, status) = next() {
            inspect(item);
            code = status;
        }
        unpack_pair((nested, nested_code))
    }

    fn unwrap_extension(Extension(value): Extension<Health>) -> Health {
        let Some((health, code)) = lookup(value) else {
            return value;
        };
        if let Some(value) = next() {
            inspect(value);
        }
        while let core::option::Option::Some(value) = next() {
            inspect(value);
        }
        health
    }

    fn classify_error(err: Error, parts: Parts) -> i32 {
        match err {
            UrlParams::InvalidUtf8InPathParam { .. } => 400,
            Error::NotFound => 404,
            Error::Other if true => 500,
            _ => match parts {
                Parts::Empty => 0,
                _ => 200,
            },
        }
    }

    fn classify_self(&self) -> bool {
        match self {
            Self::Ready => true,
            Self::Pending => true,
            _ => false,
        }
    }

    fn empty_match(&self) {
        let _empty = match self.project().inner.project() {};
    }

    fn single_match_arm(value: State) -> i32 {
        match value {
            State::Ready => 1,
        }
    }

    fn match_tuple_arm(parts: Parts) -> i32 {
        match parts {
            Parts::Status(code) => code,
            _ => 0,
        }
    }

    fn match_axum_shapes(value: State) -> i32 {
        match value {
            State::Ready | State::Pending => return 1,
            _ => 0,
        }
    }

    fn match_block_arm_without_comma(value: State) -> i32 {
        match value {
            State::Ready => {
                inspect(1);
            }
            _ => 0,
        }
    }

    fn byte_literal_nodes(value: u8) -> u8 {
        match value {
            b'\n' => b'\t',
            _ => b"ok"[0],
        }
    }
}

#[tokio::main]
async fn main() {
    let app = WebRouter::new().route("/health", get(routes::health));
    serve(app).await;
}
