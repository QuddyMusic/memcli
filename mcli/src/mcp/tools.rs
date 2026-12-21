//! Реестр MCP-тулз и диспетчер tools/call.
//! Тулзы — тонкие обёртки над детерминированной частью CLI; ошибки возвращаются
//! как Err(String) — диспетчер оформляет их как результат с isError: true.

use crate::mcp::Session;
use serde_json::{Value, json};
use std::path::PathBuf;

struct ToolDef {
    name: &'static str,
    description: &'static str,
    /// JSON Schema аргументов (inputSchema).
    schema: Value,
}

/// Схема аргумента-пути vault'а: переопределение vault'а сессии на этот вызов.
fn vault_arg() -> Value {
    json!({
        "type": "string",
        "description": "Путь к vault'у; по умолчанию — из конфигурации сервера ($AI_MEMORY_VAULT или ./memory)"
    })
}

fn tool_defs() -> Vec<ToolDef> {
    vec![
        ToolDef {
            name: "memory_search",
            description: "Гибридный поиск по памяти vault'а: BM25 (FTS5) + метаданные-скор, \
                fusion через RRF. Формат результата: путь | score | title | контекст. \
                Используй в начале работы над задачей, чтобы не полагаться на память контекста.",
            schema: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Поисковый запрос" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 10 },
                    "topic": { "type": "string", "description": "Фильтр по каталогу (например, topics)" },
                    "all": { "type": "boolean", "default": false,
                               "description": "Искать также в личном vault'е ~/ai-memory" },
                    "vault": vault_arg()
                },
                "required": ["query"]
            }),
        },
        ToolDef {
            name: "memory_rebuild",
            description: "Пересобрать .memory/index.db с нуля из markdown vault'а. \
                Вызывай после любых правок заметок (markdown — источник истины, индекс — кэш).",
            schema: json!({
                "type": "object",
                "properties": { "vault": vault_arg() }
            }),
        },
        ToolDef {
            name: "memory_stats",
            description: "Статистика индекса: число заметок и дата сборки.",
            schema: json!({
                "type": "object",
                "properties": { "vault": vault_arg() }
            }),
        },
        ToolDef {
            name: "memory_touch",
            description: "Пометить заметку использованной: access_count += 1, last_used = сегодня. \n                Вызывай при каждой существенной попытке заметки в ответе/решении.",
            schema: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string",
                               "description": "Путь заметки: относительный vault'а или абсолютный" },
                    "vault": vault_arg()
                },
                "required": ["path"]
            }),
        },
        ToolDef {
            name: "vault_init",
            description: "Идемпотентно создать структуру vault'а памяти (папки, шаблоны, \n                MEMORY.md, RULES.md, CURRENT.md, daily/_TEMPLATE.md, archive/rejected.md). \n                Существующие файлы не перезаписываются. По умолчанию — проектный vault; \n                personal: true — личный vault ~/ai-memory.",
            schema: json!({
                "type": "object",
                "properties": {
                    "vault": { "type": "string",
                               "description": "Путь vault'а; по умолчанию — из конфигурации сервера" },
                    "personal": { "type": "boolean", "default": false,
                                   "description": "Инициализировать личный vault ~/ai-memory" }
                }
            }),
        },
    ]
}

pub fn list() -> Value {
    let tools: Vec<Value> = tool_defs()
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": t.schema
            })
        })
        .collect();
    json!({ "tools": tools })
}

/// Список prompts (полноценно — микрошаг 5.8: sleep-консолидация).
pub fn prompts_list() -> Value {
    json!({ "prompts": [] })
}

pub fn prompts_get(name: &str) -> Result<Value, String> {
    Err(format!("prompt не найден: {name}"))
}

pub fn call(name: &str, arguments: Value, session: &Session) -> Result<String, String> {
    match name {
        "memory_search" => handle_search(&arguments, session),
        "memory_rebuild" => handle_rebuild(&arguments, session),
        "memory_stats" => handle_stats(&arguments, session),
        "memory_touch" => handle_touch(&arguments, session),
        "vault_init" => handle_vault_init(&arguments, session),
        other => Err(format!("тулз не найдена: {other}")),
    }
}

fn handle_search(args: &Value, session: &Session) -> Result<String, String> {
    let query = require_str(args, "query")?;
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(10)
        .clamp(1, 100) as usize;
    let topic = args.get("topic").and_then(Value::as_str);
    let all = args.get("all").and_then(Value::as_bool).unwrap_or(false);
    let (vault, explicit) = session.vault_for(args);

    // Диагностика (stderr сервера — не попадает в результат тулзы).
    eprintln!(
        "mcp search: тип={} vault={}",
        crate::context::classify(&query).label(),
        vault.display()
    );

    let out = crate::search::search(&vault, explicit, &query, topic, all)
        .map_err(|e| format!("поиск не выполнен: {e}"))?;

    // Лог запросов — датасет обучения весов; ошибка лога не ломает выдачу.
    if let Err(e) = crate::search_log::log_search(&vault, &query, &out) {
        eprintln!("предупреждение: search_log не записан: {e}");
    }

    let mut lines = Vec::new();
    if out.hits.is_empty() {
        lines.push("Ничего не найдено".to_string());
    }
    for h in out.hits.iter().take(limit) {
        lines.push(format!(
            "{} | {:.4} | {} | {}",
            h.path, h.score, h.title, h.context
        ));
    }
    Ok(lines.join("\n"))
}

fn handle_rebuild(args: &Value, session: &Session) -> Result<String, String> {
    let (vault, _) = session.vault_for(args);
    let n = crate::rebuild::rebuild(&vault).map_err(|e| format!("rebuild не выполнен: {e}"))?;
    Ok(format!(
        "Проиндексировано заметок: {} → {}",
        n,
        vault.join(".memory").join("index.db").display()
    ))
}

fn handle_stats(args: &Value, session: &Session) -> Result<String, String> {
    let (vault, _) = session.vault_for(args);
    let data = crate::stats::stats_data(&vault).map_err(|e| format!("stats не выполнен: {e}"))?;
    Ok(format!(
        "Vault: {}\nЗаметок в индексе: {}\nИндекс собран: {}",
        vault.display(),
        data.count,
        data.built
    ))
}

fn handle_touch(args: &Value, session: &Session) -> Result<String, String> {
    let path = require_str(args, "path")?;
    let (vault, _) = session.vault_for(args);
    let res = crate::touch::touch(&vault, std::path::Path::new(&path))
        .map_err(|e| format!("touch не выполнен: {e}"))?;
    Ok(format!(
        "touch: {} (access_count={}, last_used={})",
        res.rel, res.access_count, res.last_used
    ))
}

fn handle_vault_init(args: &Value, session: &Session) -> Result<String, String> {
    let personal = args
        .get("personal")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let (vault, _) = if personal && args.get("vault").is_none() {
        let home = std::env::var_os("HOME").ok_or("HOME не задан — укажи path в vault")?;
        (PathBuf::from(home).join("ai-memory"), true)
    } else {
        session.vault_for(args)
    };
    let report = crate::mcp::vault::init(&vault)?;
    if report.created.is_empty() {
        return Ok(format!("vault уже инициализирован: {}", vault.display()));
    }
    let mut lines = vec![
        format!("vault: {}", vault.display()),
        "Создано:".to_string(),
    ];
    for c in &report.created {
        lines.push(format!("- {c}"));
    }
    if !report.existed.is_empty() {
        lines.push(format!(
            "Уже существовало: {} объектов",
            report.existed.len()
        ));
    }
    lines.push("Далее: наполняй заметки и вызывай memory_rebuild после правок".to_string());
    Ok(lines.join("\n"))
}

fn require_str(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .ok_or_else(|| format!("обязательный параметр {key:?} отсутствует или пуст"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    /// Временный vault с одной заметкой; удалять вызывающей стороной.
    fn temp_vault() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "mcli-mcp-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(dir.join("topics")).unwrap();
        fs::write(
            dir.join("topics/test-note.md"),
            "---\ntags: [тест]\nimportance: 0.8\ncreated: 2026-12-21\nlast_used: 2026-12-21\naccess_count: 0\nconfidence: high\n---\n# Тестовая заметка\nКак делать rebuild в memcli.\n",
        )
        .unwrap();
        dir
    }

    fn session_for(vault: &Path) -> Session {
        Session {
            vault: vault.to_path_buf(),
            vault_explicit: true,
        }
    }

    #[test]
    fn tool_list_contains_core_tools() {
        let v = list();
        let names: Vec<&str> = v["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        for expected in [
            "memory_search",
            "memory_rebuild",
            "memory_stats",
            "memory_touch",
        ] {
            assert!(names.contains(&expected), "нет тулзы {expected}");
        }
        // У каждой тулзы есть описание и схема-объект.
        for t in v["tools"].as_array().unwrap() {
            assert!(t["description"].as_str().unwrap().len() > 10);
            assert_eq!(t["inputSchema"]["type"], "object");
        }
    }

    #[test]
    fn rebuild_search_stats_touch_roundtrip() {
        let dir = temp_vault();
        let s = session_for(&dir);

        let out = call("memory_rebuild", json!({}), &s).unwrap();
        assert!(out.contains("Проиндексировано заметок: 1"), "{out}");

        let res = call("memory_search", json!({"query": "rebuild"}), &s).unwrap();
        assert!(res.contains("topics/test-note.md"), "{res}");

        let st = call("memory_stats", json!({}), &s).unwrap();
        assert!(st.contains("Заметок в индексе: 1"), "{st}");

        let t = call("memory_touch", json!({"path": "topics/test-note.md"}), &s).unwrap();
        assert!(t.contains("access_count=1"), "{t}");
        assert!(t.contains("last_used="), "{t}");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn search_no_results_message() {
        let dir = temp_vault();
        let s = session_for(&dir);
        call("memory_rebuild", json!({}), &s).unwrap();
        let res = call(
            "memory_search",
            json!({"query": "ззз-запрос-которого-точно-нет"}),
            &s,
        )
        .unwrap();
        assert_eq!(res, "Ничего не найдено");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn vault_override_in_arguments() {
        let dir = temp_vault();
        let s = Session {
            vault: PathBuf::from("/nonexistent-vault"),
            vault_explicit: false,
        };
        call(
            "memory_rebuild",
            json!({"vault": dir.display().to_string()}),
            &s,
        )
        .unwrap();
        let res = call(
            "memory_search",
            json!({"query": "rebuild", "vault": dir.display().to_string()}),
            &s,
        )
        .unwrap();
        assert!(res.contains("test-note"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unknown_tool_is_error() {
        let dir = temp_vault();
        let s = session_for(&dir);
        let err = call("no_such_tool", json!({}), &s).unwrap_err();
        assert!(err.contains("не найдена"), "{err}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn missing_required_param_is_error() {
        let dir = temp_vault();
        let s = session_for(&dir);
        let err = call("memory_search", json!({}), &s).unwrap_err();
        assert!(err.contains("query"), "{err}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn vault_init_tool_creates_structure_and_is_idempotent() {
        let dir = temp_vault();
        // temp_vault уже содержит topics/ с заметкой — init не должен её трогать.
        let s = Session {
            vault: dir.clone(),
            vault_explicit: false,
        };
        let out = call("vault_init", json!({}), &s).unwrap();
        assert!(out.contains("MEMORY.md"), "{out}");
        assert!(dir.join("RULES.md").is_file());
        assert!(dir.join("daily/_TEMPLATE.md").is_file());
        assert!(
            dir.join("topics/test-note.md").is_file(),
            "существующая заметка цела"
        );

        let out2 = call("vault_init", json!({}), &s).unwrap();
        assert!(out2.contains("уже инициализирован"), "{out2}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn stats_without_index_is_error() {
        let dir = temp_vault();
        let s = session_for(&dir);
        let err = call("memory_stats", json!({}), &s).unwrap_err();
        assert!(err.contains("rebuild"), "{err}");
        fs::remove_dir_all(&dir).unwrap();
    }
}
