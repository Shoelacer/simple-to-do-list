use std::io;

#[derive(Debug)]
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
        name = String::from(name.to_string().trim_end());
        println!("Is it Low (L), Medium (M), or High (H) priority?");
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
        let mut id = String::new();
        println!("Enter the id of the completed task: ");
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
        let mut id = String::new();
        println!("Enter the id of the task to delete: ");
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
        if id < self.task_list.len() {
            println!(
                "{} has been deleted. Remaining tasks have been shifted forward.",
                self.task_list[id].name
            );
            self.task_list.remove(id);
        } else {
            println!("Task with id: {id} does not exist.");
        }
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
            "list" => task_list.list_tasks(),
            "complete" => task_list.complete_task(),
            "delete" => task_list.delete_task(),
            "quit" => println!("Quitting..."),
            _ => println!("Invalid Command"),
        }
    }
}
