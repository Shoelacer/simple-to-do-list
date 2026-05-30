use std::io;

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

fn main() {
    let mut command: String = String::new();

    while command.to_lowercase() != "quit" {
        command.clear();
        println!("Next Command: ");
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");
        command = command.trim_end().to_string().to_lowercase();
        match &command[..] {
            "add" => println!("Add"),
            "list" => println!("List"),
            "complete" => println!("Complete"),
            "delete" => println!("Delete"),
            "quit" => println!("Quitting..."),
            _ => println!("Invalid Command"),
        }
    }
}
