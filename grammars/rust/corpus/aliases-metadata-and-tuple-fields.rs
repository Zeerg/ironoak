#![helper(state = app::State, value = ())]

pub type Request<T = Body> = http::Request<T>;
pub type Response<T = Body> = http::Response<T>;
pub type Result<T, E = ErrorResponse> = std::result::Result<T, E>;
type Compact<T=Body>=http::Request<T>;
type CompactResult<T>=std::result::Result<T, Error>;
type Borrowed<'a, T: Clone = Body,> = &'a T;
type Buffer<const N: usize> = [u8; N];
type Plain = ();
type Comma<T> = Punctuated<T, Token![,]>;

#[diesel(table_name = users)]
struct User { id: i32 }

#[debug_handler(state = AppState)]
async fn handler() {}

#[helper(state = app::State, value = (), nested(table_name = schema::users, unit = ()), flag)]
fn metadata() { #![helper(value = ())] }

#[helper(text = "old", count = 2, ratio = 0.25, enabled = true, disabled = false, generated = include_str!("old"))]
fn old_metadata() {}

#[derive(FromRequest)] struct Extractor();
#[derive(FromRequestParts)]
struct PartsExtractor();
struct GenericEmpty<T>();
struct Single(u32,);
pub struct Pair(pub u8, pub(crate) u16,);
struct Generic<T>(T,);
struct OldSingle(u8);
struct OldPair(u8, u16);

#[derive(FromRequest)]
struct Via(#[from_request(via(Query))] Payload, #[from_request(via(axum::extract::Json))] Payload,);

enum Payloads { Empty(), Single(u8,), Pair(u8, u16,), Old(u8, u16) }
