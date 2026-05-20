use std::io;

fn main() {
    println!("Rust Sample App");
    
    println!("Enter your name:");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to read");
    
    let name = name.trim();
    println!("Hello, {}!", name);
    
    let result = calculate(10, 20);
    println!("10 + 20 = {}", result);
}

fn calculate(a: i32, b: i32) -> i32 {
    a + b
}

struct User {
    id: u32,
    name: String,
}

impl User {
    fn new(id: u32, name: &str) -> Self {
        User {
            id,
            name: name.to_string(),
        }
    }
}
