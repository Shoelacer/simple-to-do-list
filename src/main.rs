use serde::{Deserialize, Serialize};
use std::io;

#[derive(Serialize, Deserialize, Debug)]
enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Serialize, Deserialize, Debug)]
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
        print_arrow();
        io::stdin().read_line(&mut name).expect("Error");
        name = String::from(name.to_string().trim_end());
        println!("Is it Low (L), Medium (M), or High (H) priority?");
        print_arrow();
        let priority = loop {
            priority.clear();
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

#[derive(Serialize, Deserialize, Debug)]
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
    fn complete_task(&mut self) {
        println!("Enter the id of the completed task: ");
        let id = TaskList::get_id_from_user();
        if id < self.task_list.len() {
            self.task_list[id].completed = true;
            println!("{} has been marked as complete.", self.task_list[id].name);
        } else {
            println!("Task with id: {id} does not exist.");
        }
    }
    fn list_tasks(&self) {
        for task in &self.task_list {
            let complete = if task.completed {
                "Complete"
            } else {
                "Incomplete"
            };
            println!(
                "{}: {}, {:?}, {complete}",
                task.id, task.name, task.priority
            );
        }
    }
    fn delete_task(&mut self) {
        println!("Enter the id of the task to delete: ");
        let id = TaskList::get_id_from_user();
        if id < self.task_list.len() {
            println!(
                "{} has been deleted. Remaining tasks have been shifted forward.",
                self.task_list[id].name
            );
            self.task_list.remove(id);
            self.curr_id -= 1;
        } else {
            println!("Task with id: {id} does not exist.");
        }
    }
    fn get_id_from_user() -> usize {
        print_arrow();
        let mut id = String::new();
        let id: usize = loop {
            id.clear();
            io::stdin().read_line(&mut id).expect("Couldn't read line");
            match id.trim_end().parse::<usize>() {
                Ok(n) => break n,
                Err(e) => {
                    println!("Please enter a valid id (must be a non-negative integer). ");
                }
            }
        };
        id
    }
    fn save_to_file(&self, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(filename, json)?;
        Ok(())
    }
    fn load_from_file(filename: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let json = std::fs::read_to_string(filename)?;
        let task_list: TaskList = serde_json::from_str(&json)?;
        Ok(task_list)
    }
}

fn print_arrow() {
    print!("> ");
    io::Write::flush(&mut io::stdout()).unwrap_or(());
}

fn main() {
    println!("Welcome to this simple To-Do List!");
    let mut command: String = String::new();
    let filename = "to_do_list.json";
    let mut task_list = match TaskList::load_from_file(filename) {
        Ok(list) => {
            println!("Loaded {} tasks from {}", list.task_list.len(), filename);
            list
        }
        Err(_) => {
            println!("No save file found. Starting fresh.");
            TaskList::new()
        }
    };

    while command.to_lowercase() != "quit" {
        command.clear();
        println!("Type a command or type \"help\" for more info: ");
        print_arrow();

        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");
        command = command.trim_end().to_string().to_lowercase();
        match &command[..] {
            "add" => task_list.add_task(),
            "list" => task_list.list_tasks(),
            "complete" => task_list.complete_task(),
            "delete" => task_list.delete_task(),
            "quit" => {
                task_list
                    .save_to_file(filename)
                    .expect("Could not save file");
                println!("Quitting...");
            }
            "clear" => {
                task_list.task_list.clear();
                task_list.curr_id = 0;
                println!("To-Do List has been cleared.");
            }
            "help" => println!(
                "Commands:\n
                Add: Adds a task to the To-Do List with a name & priority\n
                List: Lists all current tasks in the list\n
                Complete: Marks a task of a given id as complete\n
                Delete: Deletes the task of a given id\n
                Quit: Quits the To-Do List\n
                Help: Displays this menu\n"
            ),
            _ => println!("Invalid Command"),
        }
    }
}
