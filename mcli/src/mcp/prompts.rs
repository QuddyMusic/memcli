//! MCP prompts: «sleep» — консолидация daily-заметок в семантическую память.
//! Сам сон — LLM-процесс: prompt отдаёт инструкции модели, а её детерминированные
//! шаги выполняются тулзами (daily_list_unprocessed, rejected_append и др.).

use serde_json::{Value, json};

pub const SLEEP_NAME: &str = "sleep";

const SLEEP_DESCRIPTION: &str = "Консолидация памяти (сон): обработать необработанные \
    daily-заметки в topics/procedures, отбраковку записать в archive/rejected.md, \
    обновить MEMORY.md, ротировать старые daily в archive/";

const SLEEP_PROMPT: &str = "Выполни процесс «сна» над vault'ом памяти. Vault по умолчанию — \
    сессионный; если пользователь указал путь — передавай его тулзам аргументом vault. \
    Работай только внутри vault'а; физически ничего не удаляй.\n\n\
    1. Вызови daily_list_unprocessed. Если список пуст — доложи «нечего консолидировать» \
    и остановись.\n\n\
    2. Прочитай каждую необработанную daily (daily/YYYY-MM-DD.md) и извлеки факты, \
    решения, ссылки на темы. Критерии отбраковки — пункт отбрасывается, если подходит \
    хоть один:\n\
    - дублирует уже записанное в topics/ или procedures/;\n\
    - чистый лог действий без вывода («открыл файл X», «запустил тест»);\n\
    - устаревшее, противоречащее более свежим записям (зафиксируй в отбраковке, \
    какая запись новее);\n\
    - тривиальное (мелочи, не влияющие на решения).\n\
    Всё отброшенное — вызовом rejected_append (item, reason).\n\n\
    3. Смержи сущности в topics/ и procedures/:\n\
    - обновляй существующие заметки через wiki-links; новых тем не плоди, если тема \
    уже покрыта существующей заметкой;\n\
    - новые заметки создавай из _TEMPLATE.md соответствующего каталога;\n\
    - обнови importance/last_used у тронутых заметок;\n\
    - в теле — wiki-links на источники (daily), без дублирования чужого текста;\n\
    - заметка, переросшая ~150 строк, — сплит на несколько со wiki-links.\n\
    После правок markdown вызови memory_rebuild.\n\n\
    4. Обнови MEMORY.md: карта тем отражает новые/изменённые заметки, секция \
    состояния — актуальный статус (50–100 строк).\n\n\
    5. Вызови daily_rotate (по умолчанию 30 дней): обработанные старые daily \
    переезжают в archive/.\n\n\
    6. Для каждой обработанной daily вызови daily_mark_processed.\n\n\
    7. Отчёт: сколько daily обработано; что создано/обновлено в topics/procedures; \
    что отброшено и почему.";

pub fn list() -> Value {
    json!({ "prompts": [ {
        "name": SLEEP_NAME,
        "description": SLEEP_DESCRIPTION,
        "arguments": [ {
            "name": "vault",
            "required": false,
            "description": "Путь к vault'у; по умолчанию — vault сервера"
        } ]
    } ] })
}

pub fn get(name: &str) -> Result<Value, String> {
    match name {
        SLEEP_NAME => Ok(json!({
            "description": SLEEP_DESCRIPTION,
            "messages": [ {
                "role": "user",
                "content": { "type": "text", "text": SLEEP_PROMPT }
            } ]
        })),
        other => Err(format!("prompt не найден: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_contains_sleep_prompt() {
        let v = list();
        let prompts = v["prompts"].as_array().unwrap();
        assert_eq!(prompts.len(), 1);
        assert_eq!(prompts[0]["name"], SLEEP_NAME);
        assert_eq!(prompts[0]["arguments"][0]["name"], "vault");
        assert_eq!(prompts[0]["arguments"][0]["required"], false);
    }

    #[test]
    fn sleep_prompt_mentions_helper_tools() {
        let v = get(SLEEP_NAME).unwrap();
        let text = v["messages"][0]["content"]["text"].as_str().unwrap();
        for tool in [
            "daily_list_unprocessed",
            "rejected_append",
            "memory_rebuild",
            "daily_rotate",
            "daily_mark_processed",
        ] {
            assert!(text.contains(tool), "prompt не ссылается на {tool}");
        }
        assert_eq!(v["messages"][0]["role"], "user");
    }

    #[test]
    fn unknown_prompt_is_error() {
        assert!(get("nope").is_err());
    }
}
