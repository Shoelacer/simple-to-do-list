use std::io::{self, Read};

use crate::Priority::Low;

enum Priority {
    Low,
    Medium,
    High,
}

struct Task {
    id: u32,
    name: String,
    priority: Priority,
    completed: bool,
}

struct TaskList {
    task_list: Vec<Task>,
}

impl TaskList {
    fn new() -> Self {
        TaskList {
            task_list: Vec::new(),
        }
    }
    fn add_task(&mut self) {
        println!("Task Name: ");
        let mut task = Task {
            id: 0,
            name: String::from(""),
            priority: Low,
            completed: false,
        };
        io::stdin().read_line(&mut task.name).expect("Error");
        self.task_list.push(task);
    }
}

fn main() {
    let mut command: String = String::new();
    let mut task_list = TaskList::new();

    while command.to_lowercase() != "quit" {
        command.clear();
        println!("Next Command: ");
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");
        command = command.trim_end().to_string().to_lowercase();
        match &command[..] {
            "add" => task_list.add_task(),
            "list" => println!("List"),
            "complete" => println!("Complete"),
            "delete" => println!("Delete"),
            "quit" => println!("Quitting..."),
            _ => println!("Invalid Command"),
        }
    }
}
