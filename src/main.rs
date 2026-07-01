mod todo;
mod storage;

use anyhow::Result;
use clap::{Parser, Subcommand};
use storage::{load_todos, save_todos};


#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A simple CLI todo app", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        title: String,
    },

    Get {
        id: u32
    },

    List,

    Complete {
        id:u32,
    },

    Uncomplete {
        id: u32,
    },

    Remove {
        id: u32,
    },
}

#[tokio::main]
async fn main() -> Result<()> {

    let cli = Cli::parse();

    let mut todo_list = load_todos().await?;

    match cli.command {
        Commands::Add { title } => {
            let todo = todo_list.add(title);
            println!("Added: {todo}");
            save_todos(&todo_list).await?;
        }

        Commands::Get { id } => {
            match todo_list.get(id) {
                Some(todo) => println!("{todo}"),
                None => println!("No todo found")
            }
        }

        Commands::List => {
            let todos = todo_list.list();
            if todos.is_empty() {
                println!("No todos found.");
            } else {
                for todo in todos {
                    println!("{todo}");
                }
            }
        }

        

        Commands::Complete { id } => {
            if todo_list.complete(id) {
                println!("Todo {id} marked as complete");
                save_todos(&todo_list).await?;
            } else {
                println!("Todo {id} not found")
            }
            
        }

        Commands::Uncomplete { id } => {
            if todo_list.uncomplete(id) {
                println!("Todo {id} marked as incomplete");
                save_todos(&todo_list).await?;
            } else {
                println!("Todo {id} not found");
            }
        }

        Commands::Remove { id } => {
            if todo_list.remove(id) {
                println!("Todo {id} removed");
                save_todos(&todo_list).await?;
            } else {
                println!("Todo {id} not found")
            }
        }

    }

    Ok(())
}

// use std::{any::Any, collections::HashMap};

// use serde::{Deserialize, Serialize};

// use tokio::{time::{sleep, Duration},join};

// mod todo;
// mod storage;
// // use todo::*;

// #[derive(Debug, Deserialize, Serialize)]
// struct User {
//     // #[serde(rename = "userId")]
//     id: u32,
//     name: String,
//     email: String,
// }


// async fn fetch_data_2() {
//     sleep(Duration::from_secs(2)).await;
//     println!("Data 2 fetched!");
// }

// async fn fetch_data_1() {
//     sleep(Duration::from_secs(1)).await;
//     println!("Data 1 fetched!");
// }


// #[tokio::main]
// async fn main() {

//     let mut x = Vec::new();
//     x.push(5);
//     x.push(6);
//     x.push(7);

//     let mm = x.get(4);

//     println!("{mm:?}");

//     let mut sc = HashMap::new();
//     sc.insert(String::from("Zach"), 100);
//     sc.insert(String::from("Olu"), 200);

//     let name = String::from("Olu");

//     let s = sc.get(&name);

//     match s {
//         Some(a) => {
//             println!("{}", a);
//         },

//         None => {
//             println!("Name does not exist!");
//         },
//     };
    

//     let user = User{
//         id: 1,
//         name: String::from("Zach"),
//         email: String::from("zach@email.com"),
//     };

//     println!("{user:?}");

//     let json = serde_json::to_string(&user).unwrap();
//     println!("{json}");

//     let user_json: User = serde_json::from_str(&json).unwrap();
//     println!("{user_json:?}");


//     fetch_data_2().await;
//     fetch_data_1().await;

//     join!(fetch_data_1(), fetch_data_2());

// }
