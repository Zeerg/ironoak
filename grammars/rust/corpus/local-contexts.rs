#![allow(dead_code)]

#[derive(Clone)]
struct Svc;

fn extract_path<F, Fut>(f: F)
where
    F: FnOnce(axum::extract::Path<i32>) -> Fut,
{
    let _ = f(|axum::extract::Path(id): axum::extract::Path<i32>| async move { id });
}
