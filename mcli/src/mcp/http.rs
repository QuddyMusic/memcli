//! `mcli serve` — транспорт Streamable HTTP для MCP (фаза 5.1), bound на loopback.
//! Свой минимальный HTTP/1.1: zero-deps сверх serde_json (решение 2026-12-21).
//!
//! Протокол (MCP Streamable HTTP):
//! - POST   /mcp — JSON-RPC сообщение; ответ в теле (application/json),
//!          уведомления (без id) — 202 Accepted без тела;
//! - GET    /mcp — 405 (исходящий SSE-стрим сервер не предлагает — спецификация
//!          это разрешает);
//! - DELETE /mcp — завершение сессии;
//! - OPTIONS — CORS preflight (браузерные клиенты).
//!
//! Приватность (решение пользователя): bind только loopback; память per-device;
//! проверка Host-заголовка — защита от DNS rebinding. Ценообразующий компромисс:
//! CORS `*` открывает сервер любой вкладке браузера на машине пользователя —
//! это интринсивно «браузерному доступу к памяти» (так же делает llama.cpp).
//!
//! Ограничение: один запрос на соединение (Connection: close) — пайплайнинг
//! не поддерживается; браузерные MCP-клиенты его не используют.

use crate::mcp::{Session, server};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

type Sessions = Arc<Mutex<HashMap<String, ()>>>;

/// Основной цикл: accept → поток на соединение. Работает до сигнала.
pub fn run(session: &Session, addr: &str) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(addr)?;
    eprintln!(
        "mcli serve: Streamable HTTP MCP — http://{addr}/mcp (только loopback; Ctrl-C для остановки)"
    );
    let sessions: Sessions = Arc::new(Mutex::new(HashMap::new()));
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let session = session.clone();
                let sessions = sessions.clone();
                std::thread::spawn(move || {
                    if let Err(e) = handle_connection(stream, &session, &sessions) {
                        eprintln!("mcli serve: соединение: {e}");
                    }
                });
            }
            Err(e) => eprintln!("mcli serve: accept: {e}"),
        }
    }
    Ok(())
}

struct HttpRequest {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

fn header<'a>(req: &'a HttpRequest, name: &str) -> Option<&'a str> {
    req.headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// Парсинг запроса: строка запроса → заголовки → тело по Content-Length.
/// BufReader буферизует сверх запроса — допустимо, потому что один запрос
/// на соединение (Connection: close); пайплайнинг не поддерживается.
fn parse_request(stream: &mut TcpStream) -> std::io::Result<Option<HttpRequest>> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(None); // соединение закрыто до запроса
    }
    let mut parts = request_line.trim_end().split(' ');
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("/").to_string();

    let mut headers: Vec<(String, String)> = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_lowercase(), v.trim().to_string()));
        }
    }

    let content_length: usize = header_vec_get(&headers, "content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body)?;
    }
    Ok(Some(HttpRequest {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    }))
}

fn header_vec_get<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

fn handle_connection(
    mut stream: TcpStream,
    session: &Session,
    sessions: &Sessions,
) -> std::io::Result<()> {
    let Some(req) = parse_request(&mut stream)? else {
        return Ok(());
    };
    let (status, mut headers, body) = route(&req, session, sessions);
    // CORS — на всех ответах (браузеру нужны заголовки и на ошибки).
    let cors = cors_headers();
    headers.extend(cors);
    write_response(&mut stream, status, &headers, body.as_bytes())
}

fn cors_headers() -> Vec<(String, String)> {
    vec![
        ("access-control-allow-origin".to_string(), "*".to_string()),
        (
            "access-control-allow-methods".to_string(),
            "POST, GET, OPTIONS, DELETE".to_string(),
        ),
        (
            "access-control-allow-headers".to_string(),
            "content-type, mcp-session-id, mcp-protocol-version".to_string(),
        ),
        (
            "access-control-expose-headers".to_string(),
            "mcp-session-id".to_string(),
        ),
    ]
}

fn route(
    req: &HttpRequest,
    session: &Session,
    sessions: &Sessions,
) -> (u16, Vec<(String, String)>, String) {
    // Защита от DNS rebinding: принимаем только loopback-Host.
    let host_ok = match header(req, "host") {
        Some(h) => {
            let h = h.to_lowercase();
            h.starts_with("127.0.0.1") || h.starts_with("localhost") || h.starts_with("[::1]")
        }
        None => false,
    };
    if !host_ok {
        return (
            403,
            Vec::new(),
            r#"{"error":"Host должен быть loopback (127.0.0.1/localhost/[::1])"}"#.to_string(),
        );
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("OPTIONS", _) => (204, Vec::new(), String::new()),
        ("POST", _) => handle_post(req, session, sessions),
        ("GET", "/mcp") => (
            405,
            vec![("allow".to_string(), "POST, DELETE, OPTIONS".to_string())],
            r#"{"error":"исходящий SSE-стрим не поддерживается; используйте POST"}"#.to_string(),
        ),
        ("DELETE", "/mcp") => handle_delete(req, sessions),
        _ => (
            404,
            Vec::new(),
            r#"{"error":"эндпоинт не найден; MCP Streamable HTTP: POST /mcp"}"#.to_string(),
        ),
    }
}

fn handle_post(
    req: &HttpRequest,
    session: &Session,
    sessions: &Sessions,
) -> (u16, Vec<(String, String)>, String) {
    let msg: Value = match serde_json::from_str(&req.body) {
        Ok(v) => v,
        Err(e) => {
            return (
                400,
                Vec::new(),
                format!(
                    r#"{{"jsonrpc":"2.0","id":null,"error":{{"code":-32700,"message":"Invalid JSON: {e}"}}}}"#
                ),
            );
        }
    };
    if msg.is_array() {
        return (
            400,
            Vec::new(),
            r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"batch не поддерживается"}}"#
                .to_string(),
        );
    }
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");

    // Привязка сессии: валидный Mcp-Session-Id обязателен, кроме initialize.
    if method != "initialize" {
        match header(req, "mcp-session-id") {
            Some(id) if sessions.lock().unwrap().contains_key(id) => {}
            _ => {
                return (
                    404,
                    Vec::new(),
                    r#"{"error":"неизвестная сессия; начните с initialize"}"#.to_string(),
                );
            }
        }
    }

    // Диспетчеризация — тот же handle_line, что и у stdio-сервера.
    match server::handle_line(&req.body, session) {
        Some(response) => {
            let mut headers = Vec::new();
            let body = response.to_string();
            if method == "initialize" {
                let id = new_session_id();
                sessions.lock().unwrap().insert(id.clone(), ());
                headers.push(("mcp-session-id".to_string(), id));
            }
            (200, headers, body)
        }
        // Уведомление (нет id) — 202 Accepted без тела (спека Streamable HTTP).
        None => (202, Vec::new(), String::new()),
    }
}

fn handle_delete(req: &HttpRequest, sessions: &Sessions) -> (u16, Vec<(String, String)>, String) {
    match header(req, "mcp-session-id") {
        Some(id) if sessions.lock().unwrap().remove(id).is_some() => {
            (200, Vec::new(), r#"{"deleted":true}"#.to_string())
        }
        _ => (
            404,
            Vec::new(),
            r#"{"error":"неизвестная сессия"}"#.to_string(),
        ),
    }
}

/// Идентификатор сессии: nanos + счётчик + pid в hex (без зависимостей;
/// локальный однопользовательский сервер, криптостойкость не требуется).
fn new_session_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let pid = u64::from(std::process::id());
    format!("{nanos:016x}{n:08x}{pid:08x}")
}

fn write_response(
    stream: &mut TcpStream,
    status: u16,
    headers: &[(String, String)],
    body: &[u8],
) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let mut out = format!("HTTP/1.1 {status} {reason}\r\n");
    if !body.is_empty() {
        out.push_str("content-type: application/json\r\n");
    }
    for (k, v) in headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    out.push_str(&format!(
        "content-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    ));
    stream.write_all(out.as_bytes())?;
    if !body.is_empty() {
        stream.write_all(body)?;
    }
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Сервер на случайном loopback-порту в отдельном потоке; возвращает адрес.
    fn spawn() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let session = Session {
            vault: PathBuf::from("memory"),
            vault_explicit: false,
        };
        let sessions: Sessions = Arc::new(Mutex::new(HashMap::new()));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if let Ok(stream) = stream {
                    let s = session.clone();
                    let ss = sessions.clone();
                    std::thread::spawn(move || {
                        let _ = handle_connection(stream, &s, &ss);
                    });
                }
            }
        });
        addr
    }

    fn raw(addr: &str, request: &str) -> String {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        stream.flush().unwrap();
        let mut buf = String::new();
        let _ = stream.read_to_string(&mut buf);
        buf
    }

    fn post(body: &str, session: Option<&str>, host: &str) -> String {
        let mut req = format!(
            "POST /mcp HTTP/1.1\r\nhost: {host}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n",
            body.len()
        );
        if let Some(sid) = session {
            req.push_str(&format!("mcp-session-id: {sid}\r\n"));
        }
        req.push_str("\r\n");
        req.push_str(body);
        req
    }

    fn split(resp: &str) -> (String, String) {
        let mut parts = resp.splitn(2, "\r\n\r\n");
        (
            parts.next().unwrap_or("").to_string(),
            parts.next().unwrap_or("").to_string(),
        )
    }

    fn header_of(head: &str, name: &str) -> Option<String> {
        head.lines()
            .find(|l| l.to_lowercase().starts_with(&format!("{name}:")))
            .and_then(|l| l.split_once(':').map(|(_, v)| v.trim().to_string()))
    }

    const INITIALIZE: &str = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#;
    const TOOLS_LIST: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;

    #[test]
    fn initialize_issues_session_then_tools_list_works() {
        let addr = spawn();
        let resp = raw(&addr, &post(INITIALIZE, None, "127.0.0.1"));
        let (head, body) = split(&resp);
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        let sid = header_of(&head, "mcp-session-id").expect("сессия выдана");
        let json: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["result"]["serverInfo"]["name"], "memcli");

        let resp = raw(&addr, &post(TOOLS_LIST, Some(&sid), "127.0.0.1"));
        let (head, body) = split(&resp);
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        let json: Value = serde_json::from_str(&body).unwrap();
        assert!(json["result"]["tools"].as_array().unwrap().len() >= 9);
    }

    #[test]
    fn request_without_session_is_404() {
        let addr = spawn();
        let resp = raw(&addr, &post(TOOLS_LIST, None, "127.0.0.1"));
        let (head, _) = split(&resp);
        assert!(head.starts_with("HTTP/1.1 404"), "{head}");
    }

    #[test]
    fn notification_gets_202() {
        let addr = spawn();
        let resp = raw(&addr, &post(INITIALIZE, None, "127.0.0.1"));
        let sid = header_of(&split(&resp).0, "mcp-session-id").unwrap();
        let notif = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
        let resp = raw(&addr, &post(notif, Some(&sid), "127.0.0.1"));
        let (head, body) = split(&resp);
        assert!(head.starts_with("HTTP/1.1 202"), "{head}");
        assert!(body.is_empty());
    }

    #[test]
    fn delete_terminates_session() {
        let addr = spawn();
        let resp = raw(&addr, &post(INITIALIZE, None, "127.0.0.1"));
        let sid = header_of(&split(&resp).0, "mcp-session-id").unwrap();
        let req = format!(
            "DELETE /mcp HTTP/1.1\r\nhost: 127.0.0.1\r\nmcp-session-id: {sid}\r\ncontent-length: 0\r\n\r\n"
        );
        let resp = raw(&addr, &req);
        assert!(
            split(&resp).0.starts_with("HTTP/1.1 200"),
            "{}",
            split(&resp).0
        );
        // Та же сессия после удаления — 404.
        let resp = raw(&addr, &post(TOOLS_LIST, Some(&sid), "127.0.0.1"));
        assert!(split(&resp).0.starts_with("HTTP/1.1 404"));
    }

    #[test]
    fn non_loopback_host_is_403() {
        let addr = spawn();
        let resp = raw(&addr, &post(INITIALIZE, None, "evil.example.com"));
        assert!(split(&resp).0.starts_with("HTTP/1.1 403"));
    }

    #[test]
    fn options_preflight_has_cors() {
        let addr = spawn();
        let resp = raw(
            &addr,
            "OPTIONS /mcp HTTP/1.1\r\nhost: 127.0.0.1\r\ncontent-length: 0\r\n\r\n",
        );
        let (head, _) = split(&resp);
        assert!(head.starts_with("HTTP/1.1 204"), "{head}");
        assert_eq!(
            header_of(&head, "access-control-allow-origin").unwrap(),
            "*"
        );
    }

    #[test]
    fn get_is_405() {
        let addr = spawn();
        let resp = raw(
            &addr,
            "GET /mcp HTTP/1.1\r\nhost: 127.0.0.1\r\ncontent-length: 0\r\n\r\n",
        );
        assert!(split(&resp).0.starts_with("HTTP/1.1 405"));
    }

    #[test]
    fn batch_is_rejected() {
        let addr = spawn();
        let resp = raw(&addr, &post("[]", None, "127.0.0.1"));
        assert!(split(&resp).0.starts_with("HTTP/1.1 400"));
    }
}
