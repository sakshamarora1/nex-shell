use serde_json::json;

use reqwest::blocking::Client;

pub fn query_ai(prompt: &str) -> reqwest::blocking::Response {
    let client = Client::new();

    let body = json!({
        "model": "gemma3:1b",
        "messages": [
            { "role": "user", "content": prompt }
        ],
        "stream": false
    });

    let res = client
        .post("http://localhost:11434/api/chat")
        .json(&body)
        .send()
        .unwrap();
    res
}
