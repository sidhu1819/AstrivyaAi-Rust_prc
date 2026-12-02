
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post},
    Json, Router,
};

use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

// Represents one memory
#[derive(Clone, Serialize, Deserialize)]
struct Memory {
    id: u32,
    content: String,
}

// Data stored inside the JSON file
#[derive(Serialize, Deserialize)]
struct PersistedData {
    memories: Vec<Memory>,
    next_id: u32,
}

// Request body
#[derive(Deserialize)]
struct CreateMemory {
    content: String,
}

// Search query
#[derive(Deserialize)]
struct SearchQuery {
    q: String,
}

// Memory storage engine
struct MemoryStore {
    memories: HashMap<u32, Memory>,
    next_id: u32,
    file_path: PathBuf,
}

impl MemoryStore {

    // Create storage and load existing data
    fn new() -> Self {
        let file_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("memories.json");

        let mut store = Self {
            memories: HashMap::new(),
            next_id: 1,
            file_path,
        };

        store.load_memories();

        store
    }

    // Load memories from JSON
    fn load_memories(&mut self) {

        if !self.file_path.exists() {
            println!("No existing memory file. Starting fresh.");
            return;
        }

        let data = match fs::read_to_string(&self.file_path) {
            Ok(data) => data,
            Err(error) => {
                eprintln!("Failed to read memories: {}", error);
                return;
            }
        };

        match serde_json::from_str::<PersistedData>(&data) {
            Ok(saved) => {
                self.memories = saved.memories
                    .into_iter()
                    .map(|memory| (memory.id, memory))
                    .collect();

                self.next_id = saved.next_id;

                println!("Memories loaded successfully!");
            }

            Err(error) => {
                eprintln!("Invalid memory JSON: {}", error);
            }
        }
    }

    // Save memories to JSON
    fn save_memories(&self) -> std::io::Result<()> {

        let mut memories: Vec<Memory> =
            self.memories.values().cloned().collect();

        memories.sort_by_key(|memory| memory.id);

        let data = PersistedData {
            memories,
            next_id: self.next_id,
        };

        let json = serde_json::to_string_pretty(&data)
            .map_err(std::io::Error::other)?;

        fs::write(&self.file_path, json)?;

        println!("Memories saved successfully!");

        Ok(())
    }

    // Add memory
    fn add_memory(&mut self, content: String) -> Memory {

        let id = self.next_id;

        let memory = Memory {
            id,
            content,
        };

        self.memories.insert(id, memory.clone());

        self.next_id += 1;

        memory
    }

    // Get memory
    fn get_memory(&self, id: u32) -> Option<Memory> {
        self.memories.get(&id).cloned()
    }

    // List memories
    fn list_memories(&self) -> Vec<Memory> {

        let mut memories: Vec<Memory> =
            self.memories.values().cloned().collect();

        memories.sort_by_key(|memory| memory.id);

        memories
    }

    // Delete memory
    fn delete_memory(&mut self, id: u32) -> bool {
        self.memories.remove(&id).is_some()
    }

    // Search memories
    fn search_memory(&self, keyword: &str) -> Vec<Memory> {

        let keyword = keyword.to_lowercase();

        self.memories
            .values()
            .filter(|memory| {
                memory.content.to_lowercase().contains(&keyword)
            })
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

    store.save_memories()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(memory))
}

// GET /memories
async fn list_memories(
    State(store): State<Arc<Mutex<MemoryStore>>>,
) -> Json<Vec<Memory>> {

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

    if !store.delete_memory(id) {
        return Err(StatusCode::NOT_FOUND);
    }

    store.save_memories()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::NO_CONTENT)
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
        .route(
            "/memories/{id}",
            get(get_memory).delete(delete_memory),
        )
        .route("/search", get(search_memory))
        .with_state(store);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Memory server running at http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
