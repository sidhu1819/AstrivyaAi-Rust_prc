use axum::{routing::{get, post}, extract::{Path, State}, http::StatusCode, Json, Router};

use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;

type Memory = Arc<RwLock<HashMap<String, String>>>;


#[tokio::main]


async fn main(){

    let memory: Memory = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new().route("/", get(home)).route("/memory/{key}", post(save_memory).get(read_memory).delete(delete_memory)).route("/memory", get(list_memories)).with_state(memory);


    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
    .await
    .expect("your sever if failed to ,load");

    println!("server is running on http://127.0.0.1:3000");

    axum::serve(listener, app)
    .await
    .expect("server failed to run");
}

async fn home() -> &'static str {
    "Welcome to the memory server! Use POST /memory/{key} to set a value."
}


async fn read_memory(
    State(memory): State<Memory>,
    Path(key): Path<String>,
) -> Result<String, StatusCode> {
    let memory = memory.read().await;


    match memory.get(&key) {
        Some(value) => Ok(value.clone()),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn delete_memory(
    State(memory): State<Memory>,
    Path(key): Path<String>,
) -> Result<String, StatusCode> {
    let removed = memory.write().await.remove(&key);

    match removed {
        Some(_) => Ok(format!("Deleted memory with key: {key}")),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn list_memories(
    State(memory): State<Memory>,
) -> Json<HashMap<String, String>> {
    let memory = memory.read().await;
    Json(memory.clone())
}

async fn save_memory(
    State(memory): State<Memory>,
    Path(key): Path<String>,
    body: String,
) -> (StatusCode, String) {
    let previous = memory.write().await.insert(key.clone(), body);

    let status = if previous.is_some() {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };

    let message = format!("Saved memory with key: {key}");
    (status, message)
}
