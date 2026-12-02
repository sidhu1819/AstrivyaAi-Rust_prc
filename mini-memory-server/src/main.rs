use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post},
};

use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

// Represents one memory
#[derive(Clone, Serialize)]
struct Memory {
    id: u32,
    content: String,
}

// Request body for creating a memory
#[derive(Deserialize)]
struct CreateMemory {
    content: String,
}

// Search query parameters
#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

// Memory storage engine
struct MemoryStore {
    memories: HashMap<u32, Memory>,
    next_id: u32,
}

impl MemoryStore {
    fn new() -> Self {
        Self {
            memories: HashMap::new(),
            next_id: 1,
        }
    }

    fn add_memory(&mut self, content: String) -> Memory {
        let id = self.next_id;

        let memory = Memory { id, content };

        self.memories.insert(id, memory.clone());
        self.next_id += 1;

        memory
    }

    fn get_memory(&self, id: u32) -> Option<Memory> {
        self.memories.get(&id).cloned()
    }

    fn list_memories(&self) -> Vec<Memory> {
        self.memories.values().cloned().collect()
    }

    fn delete_memory(&mut self, id: u32) -> bool {
        self.memories.remove(&id).is_some()
    }

    fn search_memory(&self, keyword: &str) -> Vec<Memory> {
        let keyword = keyword.to_lowercase();

        self.memories
            .values()
            .filter(|memory| memory.content.to_lowercase().contains(&keyword))
            .cloned()
            .collect()
    }
}

// POST /memories
async fn add_memory(
    State(store): State<Arc<Mutex<MemoryStore>>>,
    Json(payload): Json<CreateMemory>,
) -> Result<Json<Memory>, StatusCode> {
    if payload.content.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let mut store = store.lock().unwrap();

    let memory = store.add_memory(payload.content);

    Ok(Json(memory))
}

// GET /memories
async fn list_memories(State(store): State<Arc<Mutex<MemoryStore>>>) -> Json<Vec<Memory>> {
    let store = store.lock().unwrap();

    Json(store.list_memories())
}

// GET /memories/:id
async fn get_memory(
    State(store): State<Arc<Mutex<MemoryStore>>>,
    Path(id): Path<u32>,
) -> Result<Json<Memory>, StatusCode> {
    let store = store.lock().unwrap();

    match store.get_memory(id) {
        Some(memory) => Ok(Json(memory)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

// DELETE /memories/:id
async fn delete_memory(
    State(store): State<Arc<Mutex<MemoryStore>>>,
    Path(id): Path<u32>,
) -> Result<StatusCode, StatusCode> {
    let mut store = store.lock().unwrap();

    if store.delete_memory(id) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

// GET /search?q=rust
async fn search_memory(
    State(store): State<Arc<Mutex<MemoryStore>>>,
    Query(query): Query<SearchQuery>,
) -> Json<Vec<Memory>> {
    let store = store.lock().unwrap();

    Json(store.search_memory(&query.q))
}

// Application entry point
#[tokio::main]
async fn main() {
    let store = Arc::new(Mutex::new(MemoryStore::new()));

    let app = Router::new()
        .route("/memories", post(add_memory).get(list_memories))
        .route("/memories/{id}", get(get_memory).delete(delete_memory))
        .route("/search", get(search_memory))
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Memory server running at http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();
}
