# Architecture Guide

## Design Philosophy

This project follows **clean architecture** principles with clear separation of concerns:

```
┌─────────────────────────────────────────────────────────┐
│                    HTTP Layer (Axum)                    │
│              Routing, Extraction, Responses             │
├─────────────────────────────────────────────────────────┤
│             Handler Layer (handlers/*)                  │
│        Request validation, orchestration logic          │
├─────────────────────────────────────────────────────────┤
│            Domain Layer (models.rs)                     │
│         Business logic, validation rules                │
├─────────────────────────────────────────────────────────┤
│         Application Layer (state.rs)                    │
│              Dependency injection                       │
├─────────────────────────────────────────────────────────┤
│      Data Layer (storage.rs - Repository trait)        │
│          Abstract persistence interface                │
├─────────────────────────────────────────────────────────┤
│   Infrastructure Layer (InMemoryRepository)            │
│            Concrete implementations                     │
└─────────────────────────────────────────────────────────┘
```

## Key Design Patterns

### 1. Repository Pattern

The `Repository` trait abstracts data access:

```rust
#[async_trait]
pub trait Repository: Send + Sync {
    async fn create(&self, todo: Todo) -> AppResult<Todo>;
    async fn get(&self, id: Uuid) -> AppResult<Todo>;
    async fn list(&self) -> AppResult<Vec<Todo>>;
    async fn update(&self, todo: Todo) -> AppResult<Todo>;
    async fn delete(&self, id: Uuid) -> AppResult<()>;
}
```

**Benefits:**
- Swap implementations without changing handlers
- Easy testing with mock repositories
- Database-agnostic business logic

**Current implementations:**
- `InMemoryRepository` — Thread-safe hash map

**Future implementations:**
- `PostgresRepository` — Using SQLx
- `MongoRepository` — Using MongoDB driver
- `MockRepository` — For testing

### 2. Error Handling

Centralized error type with HTTP mapping:

```rust
pub enum AppError {
    NotFound,
    ValidationError(String),
    Conflict(String),
    InternalError(anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Maps to proper HTTP status codes
    }
}
```

**Benefits:**
- Consistent error responses
- Type-safe error propagation
- Easy to add new error types

### 3. Type-Safe Requests/Responses

Serde-powered serialization:

```rust
// Incoming request
pub struct CreateTodoRequest {
    pub title: String,
    pub description: Option<String>,
}

// Domain model
pub struct Todo {
    pub id: Uuid,
    pub title: String,
    // ... more fields
}

// Response wrapper
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}
```

**Benefits:**
- Compile-time validation of JSON
- No stringly-typed code
- Clear request/response contracts

### 4. Dependency Injection via State

Application state holds all services:

```rust
pub struct AppState {
    pub repository: Arc<dyn Repository>,
}

// In handlers
pub async fn list_todos(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<ApiResponse<Vec<Todo>>>> {
    let todos = state.repository.list().await?;
    Ok(Json(ApiResponse::success(todos)))
}
```

**Benefits:**
- All dependencies in one place
- Easy to mock for testing
- Clear dependency graph

## Code Organization

### `main.rs` — Application Bootstrap
- Initialize tracing
- Build router
- Start server

### `models.rs` — Domain Models
- `Todo` — Core business entity
- `CreateTodoRequest` — Input validation
- `UpdateTodoRequest` — Partial updates
- `ApiResponse<T>` — Standard response wrapper
- Validation logic embedded in domain

### `handlers/mod.rs` — HTTP Handlers
- Route handlers for each endpoint
- Extract dependencies from state
- Orchestrate business logic
- Format responses

### `storage.rs` — Data Access Layer
- `Repository` trait — Abstract interface
- `InMemoryRepository` — Hash map implementation
- Thread-safe with `Arc<RwLock>`

### `error.rs` — Error Handling
- `AppError` enum — Application error types
- `AppResult<T>` — Result type alias
- Automatic HTTP status code mapping

### `state.rs` — Application State
- `AppState` struct — Holds all services
- Factory methods for initialization

## Extension Guide

### Adding a New Endpoint

Example: Add a `/todos/search` endpoint.

**Step 1: Add handler**
```rust
// src/handlers/todos.rs
pub async fn search_todos(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchParams>,
) -> AppResult<Json<ApiResponse<Vec<Todo>>>> {
    let todos = state.repository.list().await?;
    let filtered = todos
        .into_iter()
        .filter(|t| t.title.contains(&params.q))
        .collect();
    Ok(Json(ApiResponse::success(filtered)))
}
```

**Step 2: Add route**
```rust
// src/main.rs
.route("/todos/search", get(handlers::todos::search_todos))
```

### Adding a New Error Type

Example: Add `TooManyRequests` error.

**Step 1: Add variant**
```rust
// src/error.rs
pub enum AppError {
    NotFound,
    TooManyRequests,
    // ...
}
```

**Step 2: Map to HTTP**
```rust
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::TooManyRequests => (
                StatusCode::TOO_MANY_REQUESTS,
                "Rate limit exceeded".to_string(),
            ),
            // ...
        };
        // ...
    }
}
```

### Migrating to PostgreSQL

**Step 1: Add dependencies**
```toml
sqlx = { version = "0.7", features = ["postgres", "runtime-tokio-native-tls", "uuid", "chrono"] }
```

**Step 2: Implement Repository**
```rust
// src/storage/postgres.rs
pub struct PostgresRepository {
    pool: PgPool,
}

#[async_trait]
impl Repository for PostgresRepository {
    async fn create(&self, todo: Todo) -> AppResult<Todo> {
        let row = sqlx::query_as::<_, Todo>(
            "INSERT INTO todos (id, title, description, completed, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING *"
        )
        .bind(todo.id)
        .bind(&todo.title)
        .bind(&todo.description)
        .bind(todo.completed)
        .bind(todo.created_at)
        .bind(todo.updated_at)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(row)
    }
    
    // ... implement other methods
}
```

**Step 3: Update state**
```rust
// src/state.rs
impl AppState {
    pub async fn new() -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect("postgres://user:pass@localhost/todos")
            .await
            .expect("Failed to connect to database");
        
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("Failed to run migrations");
        
        Self {
            repository: Arc::new(PostgresRepository::new(pool)),
        }
    }
}
```

**Step 4: Update main.rs**
```rust
#[tokio::main]
async fn main() {
    // ...
    let app_state = Arc::new(AppState::new().await);  // Now async
    // ...
}
```

**That's it!** All handlers work unchanged because they use the trait abstraction.

### Adding Middleware

Example: Rate limiting middleware.

```rust
use tower::ServiceBuilder;
use tower_http::limit::RequestBodyLimitLayer;

let app = Router::new()
    .route("/todos", post(handlers::todos::create_todo))
    // ...
    .layer(
        ServiceBuilder::new()
            .layer(RequestBodyLimitLayer::max(1024))
    );
```

### Adding Logging/Tracing

Already integrated with `tracing` crate:

```rust
// In handlers or repository methods
tracing::info!("Created todo: {}", todo.id);
tracing::warn!("Todo not found: {}", id);
tracing::debug!("Listed {} todos", todos.len());
```

Enable logging:
```bash
RUST_LOG=debug cargo run
```

## Testing

### Unit Tests

Models and storage:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_todo_validation() {
        let mut todo = Todo::new("Test".to_string(), None);
        todo.title = "".to_string();
        assert!(todo.validate().is_err());
    }

    #[tokio::test]
    async fn test_repository_create() {
        let repo = InMemoryRepository::new();
        let todo = Todo::new("Test".to_string(), None);
        let result = repo.create(todo).await;
        assert!(result.is_ok());
    }
}
```

Run tests:
```bash
cargo test
cargo test -- --nocapture  # Show output
cargo test storage::tests  # Specific module
```

## Performance Considerations

### Current (In-Memory)
- Response time: ~1-2ms
- Memory: ~10MB base
- Concurrent connections: Limited by file descriptors

### With PostgreSQL
- Response time: ~5-10ms (network + query)
- Memory: ~50MB with connection pool
- Concurrent connections: Thousands (with pooling)

### Optimization Opportunities
1. Add caching layer (Redis)
2. Implement pagination for list endpoint
3. Add database indexes
4. Use connection pooling (built-in with sqlx)
5. Implement request validation at handler level

## Security Considerations

**Current implementation is suitable for:**
- Development/testing
- Internal APIs
- Prototype systems

**For production, add:**

1. **Authentication**
```rust
use axum::middleware;
use tower_http::auth::RequireAuthorizationLayer;

.layer(middleware::from_fn(auth_middleware))
```

2. **Authorization**
```rust
// Check user_id matches resource owner
if todo.owner_id != current_user.id {
    return Err(AppError::Forbidden);
}
```

3. **Rate limiting**
```rust
use tower_governor::RateLimitLayer;
.layer(RateLimitLayer::per_second(10))
```

4. **HTTPS**
```bash
# Behind reverse proxy (nginx, cloudflare)
```

5. **Input sanitization**
```rust
// Already in models.rs validation
if self.title.len() > 255 { /* ... */ }
```

6. **CORS configuration**
```rust
.layer(CorsLayer::very_restrictive())
```

## Deployment

### Local Development
```bash
cargo run
```

### Docker
```bash
docker build -t clean-rust-api .
docker run -p 3000:3000 clean-rust-api
```

### Kubernetes
```bash
kubectl apply -f deployment.yaml
```

### Heroku
```bash
heroku create clean-rust-api
git push heroku main
```

---

**Questions?** Check the [README.md](README.md) for API documentation and [EXAMPLES.md](EXAMPLES.md) for usage examples.
