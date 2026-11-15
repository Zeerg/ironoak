use actix_catalog::{configure, CatalogState};
use actix_web::{http::header, http::StatusCode, test, web, App};
use serde_json::{json, Value};

fn product(name: &str, category: &str, in_stock: bool) -> Value {
    json!({"name":name,"category":category,"price_cents":1299,"in_stock":in_stock})
}

#[actix_web::test]
async fn product_lifecycle_uses_framework_services() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(CatalogState::default()))
            .configure(configure),
    )
    .await;
    let response =
        test::call_service(&app, test::TestRequest::get().uri("/health").to_request()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let health: Value = test::read_body_json(response).await;
    assert_eq!(health, json!({"status":"ok","service":"actix-catalog"}));

    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/products")
            .set_json(product("  Field notebook  ", "  Stationery  ", true))
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let location = response.headers().get(header::LOCATION).unwrap();
    assert_eq!(location.to_str().unwrap(), "/products/1");
    let created: Value = test::read_body_json(response).await;
    assert_eq!(
        created,
        json!({"data":{"id":1,"name":"Field notebook","category":"stationery","price_cents":1299,"in_stock":true}})
    );

    let response = test::call_service(
        &app,
        test::TestRequest::get().uri("/products/1").to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let fetched: Value = test::read_body_json(response).await;
    assert_eq!(fetched, created);

    let response = test::call_service(
        &app,
        test::TestRequest::put()
            .uri("/products/1")
            .set_json(json!({"name":"Travel notebook","category":"travel","price_cents":999,"in_stock":false}))
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let replaced: Value = test::read_body_json(response).await;
    assert_eq!(
        replaced,
        json!({"data":{"id":1,"name":"Travel notebook","category":"travel","price_cents":999,"in_stock":false}})
    );

    let response = test::call_service(
        &app,
        test::TestRequest::delete().uri("/products/1").to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(test::read_body(response).await.is_empty());
    let response = test::call_service(
        &app,
        test::TestRequest::get().uri("/products/1").to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let missing: Value = test::read_body_json(response).await;
    assert_eq!(missing["error"]["code"], "not_found");
}

#[actix_web::test]
async fn filters_run_before_stable_pagination() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(CatalogState::default()))
            .configure(configure),
    )
    .await;
    for input in [
        product("Pocket notebook", "stationery", true),
        product("Field notebook", "stationery", false),
        product("Travel notebook", "travel", true),
        product("Desk notebook", "stationery", true),
    ] {
        let response = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/products")
                .set_json(input)
                .to_request(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CREATED);
    }
    let response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/products?category=STATIONERY&in_stock=true&q=NOTE&offset=1&limit=1")
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let page: Value = test::read_body_json(response).await;
    assert_eq!(page["total"], 2);
    assert_eq!(page["offset"], 1);
    assert_eq!(page["limit"], 1);
    assert_eq!(page["data"].as_array().unwrap().len(), 1);
    assert_eq!(page["data"][0]["id"], 4);

    let response = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/products?offset=99")
            .to_request(),
    )
    .await;
    let page: Value = test::read_body_json(response).await;
    assert_eq!(page["total"], 4);
    assert_eq!(page["data"], json!([]));
}

#[actix_web::test]
async fn invalid_input_does_not_create_or_change_products() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(CatalogState::default()))
            .configure(configure),
    )
    .await;
    for input in [
        product(" ", "stationery", true),
        product(&"x".repeat(121), "stationery", true),
        product("Notebook", " ", true),
        product("Notebook", &"x".repeat(41), true),
        json!({"name":"Notebook","category":"stationery","price_cents":1000000001_u64,"in_stock":true}),
    ] {
        let response = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/products")
                .set_json(input)
                .to_request(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["error"]["code"], "invalid_input");
    }
    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/products")
            .set_json(product("Keep me", "stationery", true))
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created: Value = test::read_body_json(response).await;
    assert_eq!(created["data"]["id"], 1);
    let response = test::call_service(
        &app,
        test::TestRequest::put()
            .uri("/products/1")
            .set_json(product(" ", "changed", false))
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let response = test::call_service(
        &app,
        test::TestRequest::get().uri("/products/1").to_request(),
    )
    .await;
    let current: Value = test::read_body_json(response).await;
    assert_eq!(current, created);
    let response =
        test::call_service(&app, test::TestRequest::get().uri("/products").to_request()).await;
    let page: Value = test::read_body_json(response).await;
    assert_eq!(page["total"], 1);
}

#[actix_web::test]
async fn framework_rejections_use_structured_errors() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(CatalogState::default()))
            .configure(configure),
    )
    .await;
    for (uri, expected, code) in [
        ("/products/no", StatusCode::BAD_REQUEST, "invalid_path"),
        (
            "/products?limit=0",
            StatusCode::BAD_REQUEST,
            "invalid_input",
        ),
        (
            "/products?limit=101",
            StatusCode::BAD_REQUEST,
            "invalid_input",
        ),
        (
            "/products?in_stock=no",
            StatusCode::BAD_REQUEST,
            "invalid_query",
        ),
        (
            "/products?unknown=1",
            StatusCode::BAD_REQUEST,
            "invalid_query",
        ),
        ("/missing", StatusCode::NOT_FOUND, "not_found"),
    ] {
        let response =
            test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
        assert_eq!(response.status(), expected, "{uri}");
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["error"]["code"], code, "{uri}");
    }
    for (content_type, body, expected) in [
        ("application/json", "{".to_owned(), StatusCode::BAD_REQUEST),
        ("application/json", "{}".to_owned(), StatusCode::BAD_REQUEST),
        (
            "application/json",
            json!({"name":"n","category":"c","price_cents":-1,"in_stock":true}).to_string(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "application/json",
            json!({"name":"n","category":"c","price_cents":1,"in_stock":true,"extra":true})
                .to_string(),
            StatusCode::BAD_REQUEST,
        ),
        (
            "text/plain",
            "{}".to_owned(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            "application/json",
            product(&"x".repeat(17 * 1024), "c", true).to_string(),
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
    ] {
        let response = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/products")
                .insert_header((header::CONTENT_TYPE, content_type))
                .set_payload(body)
                .to_request(),
        )
        .await;
        assert_eq!(response.status(), expected);
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["error"]["code"], "invalid_json");
        assert!(body["error"]["message"].is_string());
    }
    let response = test::call_service(
        &app,
        test::TestRequest::patch().uri("/products").to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "method_not_allowed");
}

#[actix_web::test]
async fn app_instances_are_isolated() {
    let first = test::init_service(
        App::new()
            .app_data(web::Data::new(CatalogState::default()))
            .configure(configure),
    )
    .await;
    let second = test::init_service(
        App::new()
            .app_data(web::Data::new(CatalogState::default()))
            .configure(configure),
    )
    .await;
    let response = test::call_service(
        &first,
        test::TestRequest::post()
            .uri("/products")
            .set_json(product("First only", "stationery", true))
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let response = test::call_service(
        &second,
        test::TestRequest::get().uri("/products/1").to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let response = test::call_service(
        &second,
        test::TestRequest::get().uri("/products").to_request(),
    )
    .await;
    let page: Value = test::read_body_json(response).await;
    assert_eq!(page["total"], 0);
}
