use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A Todo item in the system
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Todo {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Todo {
    /// Create a new Todo
    pub fn new(title: String, description: Option<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title,
            description,
            completed: false,
            created_at: now,
            updated_at: now,
        }
    }

    /// Validate todo fields
    pub fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty() {
            return Err("Title cannot be empty".to_string());
        }
        if self.title.len() > 255 {
            return Err("Title must be 255 characters or less".to_string());
        }
        if let Some(desc) = &self.description {
            if desc.len() > 2000 {
                return Err("Description must be 2000 characters or less".to_string());
            }
        }
        Ok(())
    }
}

/// Create Todo request payload
#[derive(Debug, Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
    pub description: Option<String>,
}

impl CreateTodoRequest {
    /// Convert request to Todo domain model
    pub fn into_todo(self) -> Result<Todo, String> {
        let todo = Todo::new(self.title, self.description);
        todo.validate()?;
        Ok(todo)
    }
}

/// Update Todo request payload
#[derive(Debug, Deserialize)]
pub struct UpdateTodoRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub completed: Option<bool>,
}

impl UpdateTodoRequest {
    /// Apply updates to existing Todo
    pub fn apply_to(self, mut todo: Todo) -> Result<Todo, String> {
        if let Some(title) = self.title {
            if title.trim().is_empty() {
                return Err("Title cannot be empty".to_string());
            }
            if title.len() > 255 {
                return Err("Title must be 255 characters or less".to_string());
            }
            todo.title = title;
        }
        if let Some(description) = self.description {
            if description.len() > 2000 {
                return Err("Description must be 2000 characters or less".to_string());
            }
            todo.description = Some(description);
        }
        if let Some(completed) = self.completed {
            todo.completed = completed;
        }
        todo.updated_at = Utc::now();
        Ok(todo)
    }
}

/// Standard API response wrapper
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            timestamp: Utc::now(),
        }
    }
}

/// Standard error response
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: String,
    pub timestamp: DateTime<Utc>,
}

impl ErrorResponse {
    pub fn new(error: String) -> Self {
        Self {
            success: false,
            error,
            timestamp: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_todo_creation() {
        let todo = Todo::new("Test".to_string(), None);
        assert_eq!(todo.title, "Test");
        assert!(!todo.completed);
    }

    #[test]
    fn test_todo_validation_empty_title() {
        let mut todo = Todo::new("Test".to_string(), None);
        todo.title = "".to_string();
        assert!(todo.validate().is_err());
    }

    #[test]
    fn test_create_request_conversion() {
        let req = CreateTodoRequest {
            title: "New Todo".to_string(),
            description: None,
        };
        let todo = req.into_todo().unwrap();
        assert_eq!(todo.title, "New Todo");
    }
}
