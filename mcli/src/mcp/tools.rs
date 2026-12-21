//! Реестр MCP-тулз, prompts и диспетчер tools/call.
//! Скелет (микрошаг 5.3): список тулз пока пуст; реализация — 5.4–5.7,
//! prompts — 5.8.

use crate::mcp::Session;
use serde_json::Value;

pub fn list() -> Value {
    serde_json::json!({ "tools": [] })
}

pub fn prompts_list() -> Value {
    serde_json::json!({ "prompts": [] })
}

pub fn prompts_get(_name: &str) -> Result<Value, String> {
    Err("prompts ещё не реализованы".to_string())
}

pub fn call(_name: &str, _arguments: Value, _session: &Session) -> Result<String, String> {
    Err(format!("тулз {_name:?} ещё не реализован"))
}
