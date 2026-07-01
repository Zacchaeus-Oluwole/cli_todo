use serde::{Deserialize, Serialize};
use std::fmt::{self, write};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: u32,
    pub title: String,
    pub completed: bool,
    pub created_at: String,
}

impl Todo {
    pub fn new(id: u32, title: String) -> Self {
        Self {
            id,
            title,
            completed: false,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub fn complete(&mut self){
        self.completed = true;
    }

    pub fn uncomplete(&mut self){
        self.completed = false;
    }
}

impl fmt::Display for Todo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.completed { "√" } else { " " };
        write!(f, "[{}] {} - {}", status, self.id, self.title)
    }    
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoList {
    todos: Vec<Todo>,
    next_id: u32,
}

impl TodoList {
    pub fn new() -> Self {
        Self {
            todos: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: String) -> &Todo {
        let todo = Todo::new(self.next_id, title);
        self.next_id += 1;
        self.todos.push(todo);
        self.todos.last().unwrap()
    }

    pub fn list(&self) -> &[Todo] {
        &self.todos
    }

    pub fn get(&self, id:u32) -> Option<&Todo> {
        self.todos.iter().find(|t| t.id == id)
    }

    pub fn get_mut(&mut self, id:u32) -> Option<&mut Todo> {
        self.todos.iter_mut().find(|t| t.id == id)
    }

    pub fn remove(&mut self, id:u32) -> bool {
        let index = self.todos.iter().position(|t| t.id == id);
        if let Some(i) = index {
            self.todos.remove(i);
            true
        } else {
            false
        }
    }

    pub fn complete(&mut self, id: u32) -> bool {
        if let Some(todo) = self.get_mut(id) {
            todo.complete();
            true
        } else {
            false
        }
    }

    pub fn uncomplete(&mut self, id: u32) -> bool {
        if let Some(todo) = self.get_mut(id) {
            todo.uncomplete();
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.todos.clear();
    }
}