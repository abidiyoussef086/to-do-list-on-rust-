use std::fs::{self, OpenOptions};
use std::io::{self, Write};

const FILE: &str = "tasks.txt";

fn add_task(task: String) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(FILE)
        .expect("Could not open file");
    writeln!(file, "{}", task).expect("Could not write task");
    println!("Task added!");
}

fn list_tasks() {
    let content = fs::read_to_string(FILE).unwrap_or(String::from(""));
    if content.is_empty() {
        println!("No tasks yet.");
        return;
    }
    println!("Your Tasks:");
    for (i, line) in content.lines().enumerate() {
        println!("{}: {}", i + 1, line);
    }
}

fn remove_task(index: usize) {
    let content = fs::read_to_string(FILE).unwrap_or(String::from(""));
    let mut tasks: Vec<&str> = content.lines().collect();
    if index == 0 || index > tasks.len() {
        println!("Invalid task number");
        return;
    }
    tasks.remove(index - 1);
    let new_content = tasks.join("\n");
    fs::write(FILE, new_content).expect("Could not write file");
    println!("Task removed!");
}

fn main() {
    println!("Rust To-Do List");
    println!("1) Add Task");
    println!("2) List Tasks");
    println!("3) Remove Task");

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();

    match choice.trim() {
        "1" => {
            println!("Enter task:");
            let mut task = String::new();
            io::stdin().read_line(&mut task).unwrap();
            add_task(task.trim().to_string());
        }
        "2" => list_tasks(),
        "3" => {
            list_tasks();
            println!("Enter task number to remove:");
            let mut num = String::new();
            io::stdin().read_line(&mut num).unwrap();
            let index: usize = num.trim().parse().unwrap();
            remove_task(index);
        }
        _ => println!("Invalid option"),
    }
}
