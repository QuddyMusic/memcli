//! stdio-транспорт MCP: строки stdin → JSON-RPC 2.0 dispatch → stdout.
//! Одна строка = одно сообщение (newline-delimited JSON — требование спецификации).

use crate::mcp::{Session, rpc, tools};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

/// Версия протокола по умолчанию; если клиент прислал свою в initialize —
/// эхо его версии (практика совместимых серверов).
pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// initialize.instructions — короткий протокол для модели (MCP, раздел initialize).
pub const INSTRUCTIONS: &str = "Память агента memcli. В начале работы с задачей и \
    перед ответами о состоянии проекта вызывай memory_search, чтобы не полагаться на \
    память контекста. Использованные заметки помечай memory_touch. После правок \
    markdown в vault'е — memory_rebuild. Консолидация daily-заметок в семантическую \
    память (topics/procedures) — prompt «sleep»; его детерминированные шаги \
    доступны тулзами daily_list_unprocessed, daily_mark_processed, rejected_append, \
    daily_rotate. Структура нового vault'а — тулз vault_init.";

/// Основной цикл: читать stdin до EOF, обрабатывать сообщения, писать ответы в stdout.
/// Уведомления (без id) ответа не получают. Ошибки обработки не прерывают сессию.
pub fn run(session: &Session) -> Result<(), Box<dyn std::error::Error>> {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break, // IO-ошибка чтения — сессию закрываем
        };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(resp) = handle_line(&line, session) {
            writeln!(out, "{}", resp)?;
            out.flush()?;
        }
    }
    Ok(())
}

/// Обработка одной строки. None — ответ не требуется (уведомление/пустая строка).
pub fn handle_line(line: &str, session: &Session) -> Option<Value> {
    let req: rpc::Request = match serde_json::from_str(line) {
        Ok(r) => r,
        Err(e) => {
            return Some(rpc::error(
                None,
                rpc::PARSE_ERROR,
                format!("Invalid JSON: {e}"),
            ));
        }
    };

    if req.is_notification() {
        // Спецификация: на уведомления ответы не отправляются.
        // Мы принимаем notifications/initialized и молча игнорируем прочее.
        return None;
    }

    let id = req.id.as_ref().unwrap();
    let result = match req.method.as_str() {
        "initialize" => handle_initialize(req.params.as_ref()),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(tools::list()),
        "tools/call" => handle_tools_call(req.params.as_ref(), id, session),
        "prompts/list" => Ok(tools::prompts_list()),
        "prompts/get" => handle_prompts_get(req.params.as_ref(), id),
        _ => Err(rpc::error(
            Some(id),
            rpc::METHOD_NOT_FOUND,
            format!("Метод не найден: {}", req.method),
        )),
    };
    match result {
        Ok(v) => Some(rpc::success(id, v)),
        Err(v) => Some(v),
    }
}

fn handle_initialize(params: Option<&Value>) -> Result<Value, Value> {
    let client_version = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(Value::as_str)
        .unwrap_or(PROTOCOL_VERSION);
    Ok(json!({
        "protocolVersion": client_version,
        "capabilities": {
            "tools": { "listChanged": false },
            "prompts": { "listChanged": false }
        },
        "serverInfo": { "name": "memcli", "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS
    }))
}

/// tools/call: ошибки тулзы — это результат с isError: true (правило MCP),
/// а не JSON-RPC error; JSON-RPC error — только на некорректные параметры вызова.
fn handle_tools_call(
    params: Option<&Value>,
    id: &rpc::RequestId,
    session: &Session,
) -> Result<Value, Value> {
    let name = match params.and_then(|p| p.get("name")).and_then(Value::as_str) {
        Some(n) => n,
        None => {
            return Err(rpc::error(
                Some(id),
                rpc::INVALID_PARAMS,
                "tools/call: обязателен параметр name",
            ));
        }
    };
    let arguments = params
        .and_then(|p| p.get("arguments"))
        .cloned()
        .unwrap_or(json!({}));
    match tools::call(name, arguments, session) {
        Ok(text) => Ok(json!({ "content": [ { "type": "text", "text": text } ] })),
        Err(e) => Ok(json!({
            "content": [ { "type": "text", "text": e } ],
            "isError": true
        })),
    }
}

fn handle_prompts_get(params: Option<&Value>, id: &rpc::RequestId) -> Result<Value, Value> {
    match params.and_then(|p| p.get("name")).and_then(Value::as_str) {
        Some(name) => {
            tools::prompts_get(name).map_err(|e| rpc::error(Some(id), rpc::INVALID_PARAMS, e))
        }
        None => Err(rpc::error(
            Some(id),
            rpc::INVALID_PARAMS,
            "prompts/get: обязателен параметр name",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn session() -> Session {
        Session {
            vault: PathBuf::from("memory"),
            vault_explicit: false,
        }
    }

    #[test]
    fn initialize_returns_capabilities_and_instructions() {
        let line = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#;
        let resp = handle_line(line, &session()).unwrap();
        assert_eq!(resp["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(resp["result"]["serverInfo"]["name"], "memcli");
        assert!(resp["result"]["capabilities"]["tools"].is_object());
        assert!(
            resp["result"]["instructions"]
                .as_str()
                .unwrap()
                .contains("memory_search")
        );
    }

    #[test]
    fn initialize_without_params_uses_default_version() {
        let line = r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#;
        let resp = handle_line(line, &session()).unwrap();
        assert_eq!(resp["result"]["protocolVersion"], PROTOCOL_VERSION);
    }

    #[test]
    fn notification_gets_no_response() {
        let line = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        assert!(handle_line(line, &session()).is_none());
    }

    #[test]
    fn parse_error_has_null_id() {
        let resp = handle_line("не json", &session()).unwrap();
        assert_eq!(resp["error"]["code"], rpc::PARSE_ERROR);
        assert_eq!(resp["id"], serde_json::Value::Null);
    }

    #[test]
    fn ping_responds_empty_object() {
        let line = r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
        let resp = handle_line(line, &session()).unwrap();
        assert_eq!(resp["result"], json!({}));
    }

    #[test]
    fn unknown_method_is_error_not_panic() {
        let line = r#"{"jsonrpc":"2.0","id":3,"method":"/nope"}"#;
        let resp = handle_line(line, &session()).unwrap();
        assert_eq!(resp["error"]["code"], rpc::METHOD_NOT_FOUND);
    }

    #[test]
    fn tools_call_without_name_is_invalid_params() {
        let line = r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{}}"#;
        let resp = handle_line(line, &session()).unwrap();
        assert_eq!(resp["error"]["code"], rpc::INVALID_PARAMS);
    }
}
