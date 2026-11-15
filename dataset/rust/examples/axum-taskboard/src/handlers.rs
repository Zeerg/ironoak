use axum::{
    extract::{
        rejection::{JsonRejection, PathRejection, QueryRejection},
        Path, Query, State,
    },
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};

use crate::{
    error::ApiError,
    model::{CreateTask, Data, Health, Task, TaskPage, TaskQuery, UpdateTask},
    AppState,
};

pub(crate) async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "axum-taskboard",
    })
}

pub(crate) async fn create(
    State(state): State<AppState>,
    payload: Result<Json<CreateTask>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let task = state.create(payload.map_err(json_error)?.0)?;
    let location = format!("/tasks/{}", task.id);
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(Data { data: task }),
    ))
}

pub(crate) async fn list(
    State(state): State<AppState>,
    query: Result<Query<TaskQuery>, QueryRejection>,
) -> Result<Json<TaskPage>, ApiError> {
    let Query(query) = query.map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_query",
            "Invalid task query.",
        )
    })?;
    Ok(Json(state.list(query)?))
}

pub(crate) async fn get(
    State(state): State<AppState>,
    path: Result<Path<u64>, PathRejection>,
) -> Result<Json<Data<Task>>, ApiError> {
    Ok(Json(Data {
        data: state.get(task_id(path)?)?,
    }))
}

pub(crate) async fn update(
    State(state): State<AppState>,
    path: Result<Path<u64>, PathRejection>,
    payload: Result<Json<UpdateTask>, JsonRejection>,
) -> Result<Json<Data<Task>>, ApiError> {
    Ok(Json(Data {
        data: state.update(task_id(path)?, payload.map_err(json_error)?.0)?,
    }))
}

pub(crate) async fn delete(
    State(state): State<AppState>,
    path: Result<Path<u64>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    state.delete(task_id(path)?)?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "not_found", "Route was not found.")
}

pub(crate) async fn method_not_allowed() -> ApiError {
    ApiError::new(
        StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
        "Method is not supported for this route.",
    )
}

fn task_id(path: Result<Path<u64>, PathRejection>) -> Result<u64, ApiError> {
    path.map(|Path(id)| id).map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_path",
            "Task ID must be an unsigned integer.",
        )
    })
}

fn json_error(error: JsonRejection) -> ApiError {
    ApiError::new(error.status(), "invalid_json", "Send a valid JSON task.")
}
