use clap::{Parser, Subcommand};
use std::path::Path;

mod context;
mod dates;
mod frontmatter;
mod mcp;
mod meta_score;
mod rebuild;
mod search;
mod search_log;
mod stats;
mod touch;

#[derive(Parser)]
#[command(name = "mcli", about = "Индекс и поиск vault'а памяти агента", version)]
struct Cli {
    /// Путь к vault'у; по умолчанию $AI_MEMORY_VAULT, иначе ./memory
    #[arg(long, global = true, value_name = "PATH")]
    vault: Option<std::path::PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Пересобрать .memory/index.db с нуля из markdown vault'а
    Rebuild,
    /// Гибридный поиск: BM25 (FTS5) + метаданные-скор, fusion через RRF
    Search {
        query: String,
        /// Ограничение числа результатов
        #[arg(short, long, default_value_t = 10)]
        limit: usize,
        /// Фильтр кандидатов по каталогу (например, topics)
        #[arg(long, value_name = "DIR")]
        topic: Option<String>,
        /// Искать в обоих vault'ах (проектный + ~/ai-memory), fusion общий
        #[arg(long)]
        all: bool,
    },
    /// Пометить заметку использованной: access_count += 1, last_used = сегодня
    Touch { path: std::path::PathBuf },
    /// Статистика индекса: число заметок, дата сборки
    Stats,
    /// MCP-сервер: JSON-RPC 2.0 по stdio (тулзы памяти и sleep-prompt для клиентов)
    Mcp,
    /// MCP-сервер Streamable HTTP на loopback-адресе (браузерные и прочие клиенты)
    Serve {
        /// Адрес bind'а (только loopback: 127.0.0.1/localhost/[::1])
        #[arg(long, default_value = "127.0.0.1:8765")]
        addr: String,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let vault = resolve_vault(cli.vault.as_deref());
    match cli.command {
        Command::Rebuild => {
            let n = rebuild::rebuild(&vault)?;
            println!(
                "Проиндексировано заметок: {} → {}",
                n,
                vault.join(".memory").join("index.db").display()
            );
            Ok(())
        }
        Command::Search {
            query,
            limit,
            topic,
            all,
        } => {
            // Диагностика context-conditioning: тип запроса — в stderr,
            // чтобы не засорять stdout (формат вывода результатов не меняется).
            eprintln!("Запрос: тип={}", context::classify(&query).label());
            let out = search::search(&vault, cli.vault.is_some(), &query, topic.as_deref(), all)?;
            if out.hits.is_empty() {
                println!("Ничего не найдено");
            }
            // --limit применяется только к отображению; в лог идёт полный ранжированный список (4.3).
            for h in out.hits.iter().take(limit) {
                println!("{} | {:.4} | {} | {}", h.path, h.score, h.title, h.context);
            }
            // Лог запросов: датасет для обучения весов (фаза 4).
            // Ошибка логирования не должна ломать поиск.
            if let Err(e) = search_log::log_search(&vault, &query, &out) {
                eprintln!("Предупреждение: не удалось записать search_log: {e}");
            }
            Ok(())
        }
        Command::Touch { path } => {
            let res = touch::touch(&vault, &path)?;
            println!(
                "touch: {} (access_count={}, last_used={})",
                res.rel, res.access_count, res.last_used
            );
            Ok(())
        }
        Command::Stats => {
            stats::stats(&vault)?;
            Ok(())
        }
        Command::Mcp => {
            let session = mcp::Session {
                vault: vault.clone(),
                vault_explicit: cli.vault.is_some(),
            };
            mcp::server::run(&session)?;
            Ok(())
        }
        Command::Serve { addr } => {
            let session = mcp::Session {
                vault: vault.clone(),
                vault_explicit: cli.vault.is_some(),
            };
            mcp::http::run(&session, &addr)?;
            Ok(())
        }
    }
}

/// Явный --vault → $AI_MEMORY_VAULT → ./memory
fn resolve_vault(explicit: Option<&Path>) -> std::path::PathBuf {
    explicit
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("AI_MEMORY_VAULT").map(std::path::PathBuf::from))
        .unwrap_or_else(|| std::path::PathBuf::from("memory"))
}
