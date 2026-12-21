//! MCP-сервер memcli: JSON-RPC 2.0 по stdio.
//! Тулзы — обёртки над детерминированной частью CLI (search/rebuild/touch/stats),
//! хелперы сна и vault_init; sleep-консолидация — как MCP prompt (её выполняет модель).

use std::path::PathBuf;

pub mod rpc;
pub mod server;
pub mod tools;

/// Контекст сессии: резолв vault'а сделан один раз при старте сервера
/// (явный --vault → $AI_MEMORY_VAULT → ./memory), как в CLI.
// Поля читает диспетчер тулз (микрошаги 5.4–5.7).
#[allow(dead_code)]
pub struct Session {
    pub vault: PathBuf,
    /// vault задан явно (флаг CLI) — влияет на множитель 0.9 для --all.
    pub vault_explicit: bool,
}
