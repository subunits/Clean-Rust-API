use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::{ApiResponse, CreateTodoRequest, UpdateTodoRequest, Todo},
    state::AppState,
};

/// Create a new Todo
pub async fn create_todo(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateTodoRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<Todo>>)> {
    let todo = payload.into_todo().map_err(AppError::ValidationError)?;
    let created = state.repository.create(todo).await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(created))))
}

/// Get all Todos
pub async fn list_todos(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<ApiResponse<Vec<Todo>>>> {
    let todos = state.repository.list().await?;
    Ok(Json(ApiResponse::success(todos)))
}

/// Get a single Todo by ID
pub async fn get_todo(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ApiResponse<Todo>>> {
    let todo = state.repository.get(id).await?;
    Ok(Json(ApiResponse::success(todo)))
}

/// Update a Todo
pub async fn update_todo(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTodoRequest>,
) -> AppResult<Json<ApiResponse<Todo>>> {
    let existing = state.repository.get(id).await?;
    let updated = payload.apply_to(existing).map_err(AppError::ValidationError)?;
    let result = state.repository.update(updated).await?;

    Ok(Json(ApiResponse::success(result)))
}

/// Delete a Todo
pub async fn delete_todo(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    state.repository.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::InMemoryRepository;

    #[tokio::test]
    async fn test_create_todo_handler() {
        let state = Arc::new(AppState::new());
        let payload = CreateTodoRequest {
            title: "Test Todo".to_string(),
            description: None,
        };

        let result = create_todo(State(state), Json(payload)).await;
        assert!(result.is_ok());
    }
}
