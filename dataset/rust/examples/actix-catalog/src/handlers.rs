use actix_web::{http::header, http::StatusCode, web, HttpResponse, ResponseError};

use crate::{
    error::ApiError,
    model::{Data, Health, ProductInput, ProductQuery},
    CatalogState,
};

pub(crate) async fn health() -> HttpResponse {
    HttpResponse::Ok().json(Health {
        status: "ok",
        service: "actix-catalog",
    })
}

pub(crate) async fn create(
    state: web::Data<CatalogState>,
    payload: web::Json<ProductInput>,
) -> Result<HttpResponse, ApiError> {
    let product = state.create(payload.into_inner())?;
    Ok(HttpResponse::Created()
        .append_header((header::LOCATION, format!("/products/{}", product.id)))
        .json(Data { data: product }))
}

pub(crate) async fn list(
    state: web::Data<CatalogState>,
    query: web::Query<ProductQuery>,
) -> Result<HttpResponse, ApiError> {
    Ok(HttpResponse::Ok().json(state.list(query.into_inner())?))
}

pub(crate) async fn get(
    state: web::Data<CatalogState>,
    id: web::Path<u64>,
) -> Result<HttpResponse, ApiError> {
    Ok(HttpResponse::Ok().json(Data {
        data: state.get(id.into_inner())?,
    }))
}

pub(crate) async fn replace(
    state: web::Data<CatalogState>,
    id: web::Path<u64>,
    payload: web::Json<ProductInput>,
) -> Result<HttpResponse, ApiError> {
    Ok(HttpResponse::Ok().json(Data {
        data: state.replace(id.into_inner(), payload.into_inner())?,
    }))
}

pub(crate) async fn delete(
    state: web::Data<CatalogState>,
    id: web::Path<u64>,
) -> Result<HttpResponse, ApiError> {
    state.delete(id.into_inner())?;
    Ok(HttpResponse::NoContent().finish())
}

pub(crate) async fn not_found() -> HttpResponse {
    ApiError::new(StatusCode::NOT_FOUND, "not_found", "Route was not found.").error_response()
}

pub(crate) async fn method_not_allowed() -> HttpResponse {
    ApiError::new(
        StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
        "Method is not supported for this route.",
    )
    .error_response()
}
