use crate::error::{AppError, AppResult};
use crate::models::Todo;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

/// Repository trait for data access - enables easy switching to database
#[async_trait::async_trait]
pub trait Repository: Send + Sync {
    async fn create(&self, todo: Todo) -> AppResult<Todo>;
    async fn get(&self, id: Uuid) -> AppResult<Todo>;
    async fn list(&self) -> AppResult<Vec<Todo>>;
    async fn update(&self, todo: Todo) -> AppResult<Todo>;
    async fn delete(&self, id: Uuid) -> AppResult<()>;
}

/// In-memory repository implementation
pub struct InMemoryRepository {
    store: Arc<RwLock<HashMap<Uuid, Todo>>>,
}

impl InMemoryRepository {
    pub fn new() -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl Repository for InMemoryRepository {
    async fn create(&self, todo: Todo) -> AppResult<Todo> {
        let mut store = self.store.write().map_err(|_| {
            AppError::InternalError(anyhow::anyhow!("Failed to acquire write lock"))
        })?;

        if store.contains_key(&todo.id) {
            return Err(AppError::Conflict("Todo with this ID already exists".to_string()));
        }

        store.insert(todo.id, todo.clone());
        tracing::info!("Created todo: {}", todo.id);
        Ok(todo)
    }

    async fn get(&self, id: Uuid) -> AppResult<Todo> {
        let store = self.store.read().map_err(|_| {
            AppError::InternalError(anyhow::anyhow!("Failed to acquire read lock"))
        })?;

        store
            .get(&id)
            .cloned()
            .ok_or_else(|| {
                tracing::warn!("Todo not found: {}", id);
                AppError::NotFound
            })
    }

    async fn list(&self) -> AppResult<Vec<Todo>> {
        let store = self.store.read().map_err(|_| {
            AppError::InternalError(anyhow::anyhow!("Failed to acquire read lock"))
        })?;

        let todos: Vec<Todo> = store.values().cloned().collect();
        tracing::debug!("Listed {} todos", todos.len());
        Ok(todos)
    }

    async fn update(&self, todo: Todo) -> AppResult<Todo> {
        let mut store = self.store.write().map_err(|_| {
            AppError::InternalError(anyhow::anyhow!("Failed to acquire write lock"))
        })?;

        if !store.contains_key(&todo.id) {
            return Err(AppError::NotFound);
        }

        store.insert(todo.id, todo.clone());
        tracing::info!("Updated todo: {}", todo.id);
        Ok(todo)
    }

    async fn delete(&self, id: Uuid) -> AppResult<()> {
        let mut store = self.store.write().map_err(|_| {
            AppError::InternalError(anyhow::anyhow!("Failed to acquire write lock"))
        })?;

        if store.remove(&id).is_none() {
            return Err(AppError::NotFound);
        }

        tracing::info!("Deleted todo: {}", id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_and_get() {
        let repo = InMemoryRepository::new();
        let todo = Todo::new("Test".to_string(), None);
        let id = todo.id;

        repo.create(todo).await.unwrap();
        let retrieved = repo.get(id).await.unwrap();
        assert_eq!(retrieved.title, "Test");
    }

    #[tokio::test]
    async fn test_get_nonexistent() {
        let repo = InMemoryRepository::new();
        assert!(repo.get(Uuid::new_v4()).await.is_err());
    }

    #[tokio::test]
    async fn test_list() {
        let repo = InMemoryRepository::new();
        repo.create(Todo::new("Todo 1".to_string(), None)).await.unwrap();
        repo.create(Todo::new("Todo 2".to_string(), None)).await.unwrap();

        let todos = repo.list().await.unwrap();
        assert_eq!(todos.len(), 2);
    }
}
