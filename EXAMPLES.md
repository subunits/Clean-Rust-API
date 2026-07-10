# API Examples

All examples assume the server is running on `http://127.0.0.1:3000`

## Health Check

```bash
curl -X GET http://127.0.0.1:3000/health
```

## Create Todos

```bash
# Create first todo
curl -X POST http://127.0.0.1:3000/todos \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Learn Rust",
    "description": "Master the Rust programming language"
  }' | jq .

# Create second todo
curl -X POST http://127.0.0.1:3000/todos \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Build a microservice",
    "description": "Create a production-grade REST API"
  }' | jq .

# Create third todo (without description)
curl -X POST http://127.0.0.1:3000/todos \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Deploy to production"
  }' | jq .
```

## List All Todos

```bash
curl -X GET http://127.0.0.1:3000/todos | jq .
```

## Get Single Todo

Replace `{ID}` with a UUID from the create/list responses:

```bash
curl -X GET http://127.0.0.1:3000/todos/{ID} | jq .
```

Example:
```bash
curl -X GET http://127.0.0.1:3000/todos/550e8400-e29b-41d4-a716-446655440000 | jq .
```

## Update Todo

Update title and mark as completed:

```bash
curl -X PUT http://127.0.0.1:3000/todos/{ID} \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Master Rust",
    "completed": true
  }' | jq .
```

Update only description:

```bash
curl -X PUT http://127.0.0.1:3000/todos/{ID} \
  -H "Content-Type: application/json" \
  -d '{
    "description": "Added more details here"
  }' | jq .
```

Toggle completion:

```bash
curl -X PUT http://127.0.0.1:3000/todos/{ID} \
  -H "Content-Type: application/json" \
  -d '{
    "completed": false
  }' | jq .
```

## Delete Todo

```bash
curl -X DELETE http://127.0.0.1:3000/todos/{ID}
```

Example:
```bash
curl -X DELETE http://127.0.0.1:3000/todos/550e8400-e29b-41d4-a716-446655440000
```

## Error Cases

### Try to get non-existent todo (404)

```bash
curl -X GET http://127.0.0.1:3000/todos/00000000-0000-0000-0000-000000000000 | jq .
```

Expected response:
```json
{
  "success": false,
  "error": "Resource not found"
}
```

### Try to create todo with empty title (400)

```bash
curl -X POST http://127.0.0.1:3000/todos \
  -H "Content-Type: application/json" \
  -d '{
    "title": ""
  }' | jq .
```

Expected response:
```json
{
  "success": false,
  "error": "Validation error: Title cannot be empty"
}
```

### Try to create todo with very long title (400)

```bash
curl -X POST http://127.0.0.1:3000/todos \
  -H "Content-Type: application/json" \
  -d '{
    "title": "'$(python3 -c "print('x' * 300)")'"
  }' | jq .
```

Expected response:
```json
{
  "success": false,
  "error": "Validation error: Title must be 255 characters or less"
}
```

## Quick Test Script

Save as `test.sh` and run `bash test.sh`:

```bash
#!/bin/bash

BASE_URL="http://127.0.0.1:3000"

echo "=== Health Check ==="
curl -s $BASE_URL/health | jq .
echo ""

echo "=== Creating todos ==="
TODO1=$(curl -s -X POST $BASE_URL/todos \
  -H "Content-Type: application/json" \
  -d '{"title":"Learn Rust","description":"Master async"}' | jq -r '.data.id')
echo "Created todo 1: $TODO1"

TODO2=$(curl -s -X POST $BASE_URL/todos \
  -H "Content-Type: application/json" \
  -d '{"title":"Build API"}' | jq -r '.data.id')
echo "Created todo 2: $TODO2"
echo ""

echo "=== List all todos ==="
curl -s $BASE_URL/todos | jq .
echo ""

echo "=== Get single todo ==="
curl -s $BASE_URL/todos/$TODO1 | jq .
echo ""

echo "=== Update todo ==="
curl -s -X PUT $BASE_URL/todos/$TODO1 \
  -H "Content-Type: application/json" \
  -d '{"completed":true}' | jq .
echo ""

echo "=== Delete todo ==="
curl -s -X DELETE $BASE_URL/todos/$TODO2
echo "Deleted todo 2"
echo ""

echo "=== List remaining todos ==="
curl -s $BASE_URL/todos | jq .
```

## Using Python requests

```python
import requests
import json

BASE_URL = "http://127.0.0.1:3000"

# Health check
resp = requests.get(f"{BASE_URL}/health")
print("Health:", resp.json())

# Create todo
payload = {"title": "Learn Rust", "description": "Master async"}
resp = requests.post(f"{BASE_URL}/todos", json=payload)
todo_id = resp.json()["data"]["id"]
print(f"Created todo: {todo_id}")

# List todos
resp = requests.get(f"{BASE_URL}/todos")
print(f"Total todos: {len(resp.json()['data'])}")

# Get single
resp = requests.get(f"{BASE_URL}/todos/{todo_id}")
print("Todo:", resp.json()["data"])

# Update
payload = {"completed": True}
resp = requests.put(f"{BASE_URL}/todos/{todo_id}", json=payload)
print("Updated:", resp.json()["data"]["completed"])

# Delete
resp = requests.delete(f"{BASE_URL}/todos/{todo_id}")
print(f"Delete status: {resp.status_code}")
```

## Using JavaScript/Node.js

```javascript
const BASE_URL = "http://127.0.0.1:3000";

// Health check
fetch(`${BASE_URL}/health`)
  .then(r => r.json())
  .then(d => console.log("Health:", d));

// Create todo
const createTodo = async () => {
  const resp = await fetch(`${BASE_URL}/todos`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      title: "Learn Rust",
      description: "Master async"
    })
  });
  const data = await resp.json();
  return data.data.id;
};

// List todos
const listTodos = async () => {
  const resp = await fetch(`${BASE_URL}/todos`);
  const data = await resp.json();
  console.log("Todos:", data.data);
};

// Run examples
(async () => {
  const todoId = await createTodo();
  console.log("Created:", todoId);
  await listTodos();
})();
```
