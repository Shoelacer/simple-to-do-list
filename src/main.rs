use std::io::{self, Read};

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

impl Task {
    fn new(id: u32) -> Self {
        let mut name = String::new();
        let mut priority = String::new();
        println!("Describe the task: ");
        io::stdin().read_line(&mut name).expect("Error");
        println!("Is it Low (L), Medium (M), or High (H) priority?");
        let priority = loop {
            io::stdin().read_line(&mut priority).expect("Error");
            priority = priority.to_string().trim_end().to_uppercase();
            match &priority[..] {
                "L" => {
                    break Priority::Low;
                }
                "M" => {
                    break Priority::Medium;
                }
                "H" => {
                    break Priority::High;
                }
                _ => println!("Please describe the priority with an L, M, or H:"),
            }
        };

        Self {
            id,
            name,
            priority,
            completed: false,
        }
    }
}

struct TaskList {
    task_list: Vec<Task>,
    curr_id: u32,
}

impl TaskList {
    fn new() -> Self {
        TaskList {
            task_list: Vec::new(),
            curr_id: 0,
        }
    }
    fn add_task(&mut self) {
        let task = Task::new(self.curr_id);
        self.task_list.push(task);
        self.curr_id += 1;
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
