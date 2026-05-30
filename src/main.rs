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
    while command != "quit" {
        command.clear();
        println!("Next...");
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");
        command = command.trim_end().to_string();
    }
}
