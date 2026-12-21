//! Типы JSON-RPC 2.0 для MCP-сервера (транспорт stdio).
//! Минимальный набор: то, что требуется спецификацией MCP и которым
//! мы реально пользуемся. Только serde — без frameworks.

use serde::Deserialize;
use serde_json::Value;

/// Идентификатор запроса: число или строка (спека MCP разрешает оба).
#[derive(Debug, Clone, PartialEq, serde::Serialize, Deserialize)]
#[serde(untagged)]
pub enum RequestId {
    Num(i64),
    Str(String),
}

/// Входящий запрос. `jsonrpc` accepting-поле (спека требует "2.0",
/// но строго не валидируем — лишняя строгость только вредит).
#[derive(Debug, Deserialize)]
pub struct Request {
    #[serde(default)]
    #[allow(dead_code)]
    pub jsonrpc: String,
    /// None ⇒ уведомление (ответ не отправляется — правило спецификации).
    #[serde(default)]
    pub id: Option<RequestId>,
    pub method: String,
    #[serde(default)]
    pub params: Option<Value>,
}

impl Request {
    pub fn is_notification(&self) -> bool {
        self.id.is_none()
    }
}

/// Коды ошибок JSON-RPC, используемые сервером (спека, раздел 4.4 + pre-defined).
pub const PARSE_ERROR: i32 = -32700;
// INVALID_REQUEST/INTERNAL_ERROR — резерв спецификации; используются по мере
//обвязки диспетчера (микрошаги 5.4+).
#[allow(dead_code)]
pub const INVALID_REQUEST: i32 = -32600;
pub const METHOD_NOT_FOUND: i32 = -32601;
pub const INVALID_PARAMS: i32 = -32602;
#[allow(dead_code)]
pub const INTERNAL_ERROR: i32 = -32603;

/// Успешный ответ (собирается в Value — id може быть числом или строкой).
pub fn success(id: &RequestId, result: Value) -> Value {
    serde_json::json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// Ответ с ошибкой. `id: None` — id восстановить нельзя (parse error и т.п.),
/// тогда в ответе id = null (правило спецификации).
pub fn error(id: Option<&RequestId>, code: i32, message: impl Into<String>) -> Value {
    let message: String = message.into();
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_request_with_numeric_id() {
        let req: Request =
            serde_json::from_str(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#).unwrap();
        assert_eq!(req.method, "tools/list");
        assert_eq!(req.id, Some(RequestId::Num(1)));
        assert!(req.params.is_none());
        assert!(!req.is_notification());
    }

    #[test]
    fn parses_request_with_string_id_and_params() {
        let req: Request = serde_json::from_str(
            r#"{"jsonrpc":"2.0","id":"abc","method":"tools/call","params":{"name":"x"}}"#,
        )
        .unwrap();
        assert_eq!(req.id, Some(RequestId::Str("abc".to_string())));
        assert!(req.params.is_some());
    }

    #[test]
    fn parses_notification_without_id() {
        let req: Request =
            serde_json::from_str(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
                .unwrap();
        assert!(req.is_notification());
        assert_eq!(req.id, None);
    }

    #[test]
    fn rejects_request_without_method() {
        let bad = serde_json::from_str::<Request>(r#"{"jsonrpc":"2.0","id":1}"#);
        assert!(bad.is_err());
    }

    #[test]
    fn success_serializes_id_untagged() {
        let v = success(&RequestId::Num(7), serde_json::json!({ "ok": true }));
        assert_eq!(v["jsonrpc"], "2.0");
        assert_eq!(v["id"], 7);
        assert_eq!(v["result"]["ok"], true);

        let v = success(&RequestId::Str("z".into()), serde_json::json!(null));
        assert_eq!(v["id"], "z");
    }

    #[test]
    fn error_serializes_null_id_when_unknown() {
        let v = error(None, PARSE_ERROR, "Invalid JSON");
        assert_eq!(v["id"], serde_json::Value::Null);
        assert_eq!(v["error"]["code"], PARSE_ERROR);
        assert_eq!(v["error"]["message"], "Invalid JSON");
    }

    #[test]
    fn error_with_known_id() {
        let id = RequestId::Num(3);
        let v = error(Some(&id), METHOD_NOT_FOUND, "no such method");
        assert_eq!(v["id"], 3);
        assert_eq!(v["error"]["code"], METHOD_NOT_FOUND);
    }
}
