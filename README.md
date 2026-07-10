# Clean Rust API - Production-Grade CRUD Service

A **100% clean, production-ready Rust REST API** with proper layered architecture, comprehensive error handling, type safety, and full CRUD operations. Built on Axum, with battle-tested patterns for scalability.

## 🏗️ Architecture

```
┌─────────────────────────────────────────┐
│     HTTP Handlers (Axum Routes)         │
├─────────────────────────────────────────┤
│     Request/Response Models (Serde)    │
├─────────────────────────────────────────┤
│     Error Handling (AppError)           │
├─────────────────────────────────────────┤
│     Repository Pattern (Trait)          │
├─────────────────────────────────────────┤
│     In-Memory Storage (Arc<RwLock>)    │
└─────────────────────────────────────────┘
```

**Clean separation of concerns:**
- **Handlers** — HTTP layer, request validation, response formatting
- **Models** — Domain entities with validation logic
- **Storage** — Abstracted repository pattern (easily swap to PostgreSQL, MongoDB, etc.)
- **Error** — Centralized error mapping to HTTP status codes
- **State** — Application state injection

## ✨ Features

✅ Full CRUD REST API for Todos  
✅ UUID-based IDs with automatic generation  
✅ Timestamps (created_at, updated_at)  
✅ Comprehensive validation  
✅ Proper HTTP status codes  
✅ Centralized error handling  
✅ Request/response logging with tracing  
✅ CORS support  
✅ Repository pattern (easy database migration)  
✅ Async/await throughout  
✅ Type-safe error handling  
✅ Unit tests  

## 🚀 Quick Start

### Prerequisites
- Rust 1.70+ (`rustup update`)
- Cargo

### Run the server

```bash
cargo run
```

Expected output:
```
🚀 Server running on http://127.0.0.1:3000
   Health check: http://127.0.0.1:3000/health
```

## 📡 API Endpoints

### Health Check
```bash
GET /health

curl http://127.0.0.1:3000/health
```

Response:
```json
{
  "status": "healthy",
  "version": "1.0.0",
  "service": "clean-rust-api"
}
```

### Create Todo
```bash
POST /todos
Content-Type: application/json

curl -X POST http://127.0.0.1:3000/todos \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Learn Rust",
    "description": "Master async patterns and CRUD operations"
  }'
```

Response (201 Created):
```json
{
  "success": true,
  "data": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Learn Rust",
    "description": "Master async patterns and CRUD operations",
    "completed": false,
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-15T10:30:00Z"
  },
  "error": null,
  "timestamp": "2024-01-15T10:30:00Z"
}
```

### List All Todos
```bash
GET /todos

curl http://127.0.0.1:3000/todos
```

Response (200 OK):
```json
{
  "success": true,
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "title": "Learn Rust",
      "description": "Master async patterns",
      "completed": false,
      "created_at": "2024-01-15T10:30:00Z",
      "updated_at": "2024-01-15T10:30:00Z"
    }
  ],
  "error": null,
  "timestamp": "2024-01-15T10:30:00Z"
}
```

### Get Single Todo
```bash
GET /todos/:id

curl http://127.0.0.1:3000/todos/550e8400-e29b-41d4-a716-446655440000
```

Response (200 OK):
```json
{
  "success": true,
  "data": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Learn Rust",
    "description": "Master async patterns",
    "completed": false,
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-15T10:30:00Z"
  },
  "error": null,
  "timestamp": "2024-01-15T10:30:00Z"
}
```

### Update Todo
```bash
PUT /todos/:id
Content-Type: application/json

curl -X PUT http://127.0.0.1:3000/todos/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Master Rust",
    "completed": true
  }'
```

Response (200 OK):
```json
{
  "success": true,
  "data": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Master Rust",
    "description": "Master async patterns",
    "completed": true,
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-15T10:31:00Z"
  },
  "error": null,
  "timestamp": "2024-01-15T10:31:00Z"
}
```

### Delete Todo
```bash
DELETE /todos/:id

curl -X DELETE http://127.0.0.1:3000/todos/550e8400-e29b-41d4-a716-446655440000
```

Response (204 No Content) — empty body

## 🛑 Error Handling

All errors return JSON with appropriate HTTP status codes:

### 400 Bad Request (Validation Error)
```bash
curl -X POST http://127.0.0.1:3000/todos \
  -H "Content-Type: application/json" \
  -d '{"title": ""}'
```

Response:
```json
{
  "success": false,
  "error": "Validation error: Title cannot be empty"
}
```

### 404 Not Found
```bash
curl http://127.0.0.1:3000/todos/00000000-0000-0000-0000-000000000000
```

Response:
```json
{
  "success": false,
  "error": "Resource not found"
}
```

### 500 Internal Server Error
Rare; indicates a server-side issue. Check logs.

## 🏷️ Validation Rules

- **Title**: Required, 1-255 characters
- **Description**: Optional, max 2000 characters
- **Completed**: Optional boolean (defaults to `false`)

## 🧪 Testing

Run all tests:
```bash
cargo test
```

Run tests with output:
```bash
cargo test -- --nocapture
```

## 📦 Project Structure

```
clean-rust-api/
├── Cargo.toml              # Dependencies
├── src/
│   ├── main.rs            # App initialization & routing
│   ├── models.rs          # Domain models + validation
│   ├── handlers/          # HTTP request handlers
│   │   ├── mod.rs
│   │   ├── health.rs      # Health check
│   │   └── todos.rs       # CRUD operations
│   ├── storage.rs         # Repository pattern & in-memory impl
│   ├── error.rs           # Error types & HTTP mapping
│   └── state.rs           # App state management
└── README.md
```

## 🔄 Database Migration

To swap **in-memory storage** for **PostgreSQL**:

1. Implement the `Repository` trait for PostgreSQL:

```rust
pub struct PostgresRepository {
    pool: PgPool,
}

#[async_trait]
impl Repository for PostgresRepository {
    async fn create(&self, todo: Todo) -> AppResult<Todo> {
        // SQL: INSERT INTO todos ...
    }
    // ... implement other methods
}
```

2. Update `AppState::new()` in `state.rs`:

```rust
impl AppState {
    pub fn new() -> Self {
        let pool = PgPoolOptions::new()
            .connect("postgres://user:password@localhost/todos")
            .await
            .unwrap();
        
        Self {
            repository: Arc::new(PostgresRepository::new(pool)),
        }
    }
}
```

That's it! All handlers remain unchanged because they use the trait abstraction.

## 🔍 Logging

Enable debug logging:
```bash
RUST_LOG=debug cargo run
```

Enable trace logging:
```bash
RUST_LOG=trace cargo run
```

## 🐳 Docker

Create `Dockerfile`:

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/clean-rust-api /usr/local/bin/
EXPOSE 3000
CMD ["clean-rust-api"]
```

Build and run:
```bash
docker build -t clean-rust-api .
docker run -p 3000:3000 clean-rust-api
```

## 📊 Performance

- **Response time**: ~1-2ms per request (in-memory)
- **Concurrent requests**: Handles thousands simultaneously (Tokio async)
- **Memory**: ~10MB base + storage

## 🛠️ Development

### Format code
```bash
cargo fmt
```

### Lint
```bash
cargo clippy
```

### Build release binary
```bash
cargo build --release
```

Output: `target/release/clean-rust-api`

## 📝 Notes

- No external databases required (in-memory storage)
- Thread-safe through `Arc<RwLock<HashMap>>`
- Data resets on server restart
- Easy to extend with new endpoints
- Production-ready error handling

## 📄 License

MIT

---

**Built with:** Axum • Tokio • Serde • UUID • Chrono

