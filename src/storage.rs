use crate::todo::TodoList;
use anyhow::Result;
use tokio::fs as async_fs;

const STORAGE_FILE: &str = "todos.json";

pub async fn load_todos() -> Result<TodoList> {
    match async_fs::read_to_string(STORAGE_FILE).await {
        Ok(content) => {
            let todo_list: TodoList = serde_json::from_str(&content)?;
            Ok(todo_list)
        }
        Err(_) => Ok(TodoList::new())
    }
}

pub async fn save_todos(todo_list: &TodoList) -> Result<()> {
    let json = serde_json::to_string_pretty(todo_list)?;
    async_fs::write(STORAGE_FILE, json).await?;
    Ok(())
}