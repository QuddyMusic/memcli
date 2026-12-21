//! MCP-сервер memcli: JSON-RPC 2.0 по stdio.
//! Тулзы — обёртки над детерминированной частью CLI (search/rebuild/touch/stats),
//! хелперы сна и vault_init; sleep-консолидация — как MCP prompt (её выполняет модель).

use std::path::PathBuf;

pub mod http;
pub mod prompts;
pub mod rpc;
pub mod server;
pub mod sleep;
pub mod tools;
pub mod vault;

/// Контекст сессии: резолв vault'а сделан один раз при старте сервера
/// (явный --vault → $AI_MEMORY_VAULT → ./memory), как в CLI.
#[derive(Clone)]
pub struct Session {
    pub vault: PathBuf,
    /// vault задан явно (флаг CLI) — влияет на множитель 0.9 для --all.
    pub vault_explicit: bool,
}

impl Session {
    /// vault для конкретного вызова: аргумент tools/call `vault` перекрывает
    /// сессионный; при переопределении вызов считается «явным» (как --vault в CLI).
    pub fn vault_for(&self, args: &serde_json::Value) -> (PathBuf, bool) {
        match args.get("vault").and_then(serde_json::Value::as_str) {
            Some(v) => (PathBuf::from(v), true),
            None => (self.vault.clone(), self.vault_explicit),
        }
    }
}
