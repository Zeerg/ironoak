use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
    Router,
};
use axum_taskboard::{app, AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

async fn send(router: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, body)
}

fn request(method: Method, uri: &str, body: Option<Value>) -> Request<Body> {
    let builder = Request::builder().method(method).uri(uri);
    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    }
}

#[tokio::test]
async fn task_lifecycle_uses_framework_routes() {
    let router = app(AppState::default());
    let (status, health) = send(&router, request(Method::GET, "/health", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health, json!({"status":"ok","service":"axum-taskboard"}));

    let response = router
        .clone()
        .oneshot(request(
            Method::POST,
            "/tasks",
            Some(json!({"title":"  Review notes  "})),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(response.headers()[header::LOCATION], "/tasks/1");
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let created: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        created,
        json!({"data":{"id":1,"title":"Review notes","completed":false}})
    );

    let (status, fetched) = send(&router, request(Method::GET, "/tasks/1", None)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched, created);

    let (status, updated) = send(
        &router,
        request(
            Method::PATCH,
            "/tasks/1",
            Some(json!({"title":"Ship notes","completed":true})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        updated,
        json!({"data":{"id":1,"title":"Ship notes","completed":true}})
    );

    let (status, body) = send(&router, request(Method::DELETE, "/tasks/1", None)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_null());
    let (status, body) = send(&router, request(Method::GET, "/tasks/1", None)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}

#[tokio::test]
async fn filters_run_before_stable_pagination() {
    let router = app(AppState::default());
    for title in ["Task one", "Task two", "Task three"] {
        let (status, _) = send(
            &router,
            request(Method::POST, "/tasks", Some(json!({"title":title}))),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, _) = send(
        &router,
        request(Method::PATCH, "/tasks/2", Some(json!({"completed":true}))),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, page) = send(
        &router,
        request(
            Method::GET,
            "/tasks?completed=false&q=TASK&offset=1&limit=1",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 2);
    assert_eq!(page["offset"], 1);
    assert_eq!(page["limit"], 1);
    assert_eq!(page["data"].as_array().unwrap().len(), 1);
    assert_eq!(page["data"][0]["id"], 3);

    let (_, page) = send(&router, request(Method::GET, "/tasks?offset=99", None)).await;
    assert_eq!(page["total"], 3);
    assert_eq!(page["data"], json!([]));
}

#[tokio::test]
async fn input_errors_have_json_responses_and_do_not_mutate_state() {
    let router = app(AppState::default());
    for (payload, expected, code) in [
        (
            json!({"title":" "}),
            StatusCode::BAD_REQUEST,
            "invalid_input",
        ),
        (
            json!({"title":"x".repeat(121)}),
            StatusCode::BAD_REQUEST,
            "invalid_input",
        ),
        (
            json!({"title":"valid","extra":true}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_json",
        ),
        (
            json!({"title":42}),
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_json",
        ),
    ] {
        let (status, body) = send(&router, request(Method::POST, "/tasks", Some(payload))).await;
        assert_eq!(status, expected);
        assert_eq!(body["error"]["code"], code);
        assert!(body["error"]["message"].is_string());
    }
    let (status, _) = send(
        &router,
        request(Method::POST, "/tasks", Some(json!({"title":"Keep me"}))),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    for payload in [json!({}), json!({"title":" ","completed":true})] {
        let (status, body) = send(&router, request(Method::PATCH, "/tasks/1", Some(payload))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "invalid_input");
    }
    let (_, task) = send(&router, request(Method::GET, "/tasks/1", None)).await;
    assert_eq!(task["data"]["title"], "Keep me");
    assert_eq!(task["data"]["completed"], false);
    let (_, page) = send(&router, request(Method::GET, "/tasks", None)).await;
    assert_eq!(page["total"], 1);
}

#[tokio::test]
async fn framework_rejections_use_structured_errors() {
    let router = app(AppState::default());
    for (uri, expected, code) in [
        ("/tasks/no", StatusCode::BAD_REQUEST, "invalid_path"),
        ("/tasks?limit=0", StatusCode::BAD_REQUEST, "invalid_input"),
        ("/tasks?limit=101", StatusCode::BAD_REQUEST, "invalid_input"),
        (
            "/tasks?completed=no",
            StatusCode::BAD_REQUEST,
            "invalid_query",
        ),
        ("/tasks?unknown=1", StatusCode::BAD_REQUEST, "invalid_query"),
        ("/missing", StatusCode::NOT_FOUND, "not_found"),
    ] {
        let (status, body) = send(&router, request(Method::GET, uri, None)).await;
        assert_eq!(status, expected, "{uri}");
        assert_eq!(body["error"]["code"], code, "{uri}");
    }
    for (content_type, body, expected) in [
        ("application/json", "{".to_owned(), StatusCode::BAD_REQUEST),
        (
            "text/plain",
            "{}".to_owned(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            "application/json",
            json!({"title":"x".repeat(17 * 1024)}).to_string(),
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
    ] {
        let raw = Request::builder()
            .method(Method::POST)
            .uri("/tasks")
            .header(header::CONTENT_TYPE, content_type)
            .body(Body::from(body))
            .unwrap();
        let (status, body) = send(&router, raw).await;
        assert_eq!(status, expected);
        assert_eq!(body["error"]["code"], "invalid_json");
    }
    let (status, body) = send(&router, request(Method::PUT, "/tasks", None)).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"]["code"], "method_not_allowed");
}

#[tokio::test]
async fn app_instances_are_isolated() {
    let first = app(AppState::default());
    let second = app(AppState::default());
    let (_, created) = send(
        &first,
        request(Method::POST, "/tasks", Some(json!({"title":"First only"}))),
    )
    .await;
    assert_eq!(created["data"]["id"], 1);
    let (status, _) = send(&second, request(Method::GET, "/tasks/1", None)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, page) = send(&second, request(Method::GET, "/tasks", None)).await;
    assert_eq!(page["total"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_creates_have_unique_ids() {
    let router = app(AppState::default());
    let first_router = router.clone();
    let second_router = router.clone();
    let first = tokio::spawn(async move {
        send(
            &first_router,
            request(Method::POST, "/tasks", Some(json!({"title":"First"}))),
        )
        .await
    });
    let second = tokio::spawn(async move {
        send(
            &second_router,
            request(Method::POST, "/tasks", Some(json!({"title":"Second"}))),
        )
        .await
    });
    let (first_status, first_body) = first.await.unwrap();
    let (second_status, second_body) = second.await.unwrap();
    assert_eq!(first_status, StatusCode::CREATED);
    assert_eq!(second_status, StatusCode::CREATED);
    let mut ids = [
        first_body["data"]["id"].as_u64().unwrap(),
        second_body["data"]["id"].as_u64().unwrap(),
    ];
    ids.sort_unstable();
    assert_eq!(ids, [1, 2]);
    let (_, page) = send(&router, request(Method::GET, "/tasks", None)).await;
    assert_eq!(page["total"], 2);
}
