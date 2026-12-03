use std::collections::HashMap;

fn main() {
    let mut memory: HashMap<String, String> = HashMap::new();

    memory.insert("name".to_string(), "Rust".to_string());
    memory.insert("goal".to_string(), "build a memory server".to_string());

    let saved_name = memory.get("name");
    println!("name: {saved_name:?}");

    memory.remove("name");
    println!("after removing name: {memory:?}");
}