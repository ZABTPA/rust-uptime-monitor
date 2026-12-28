use std::io::{self, Write};

struct Service {
    name: String,
    url: String,
    status: Option<bool>,
    response_timer_ms: Option<u128>,
}

impl Service {
    fn new(name: String, url: String,) -> Self {
        Self { name, url, status: None, response_timer_ms: None }
    }
}

//clear screen
fn clear() {
    clearscreen::clear().expect("screen acnt be cleared")
}

//user_inupt
fn user_input(prompt: &str) -> Option<String> {
    print!("{prompt}");
    io::stdout().flush().ok()?;
    let mut buf = String::new();
    match io::stdin().read_line(&mut buf) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(buf.trim().to_string())
    }
}

fn main_menu() {
    loop {
        println!("=== UPTIME MONITOR ===\n");
        let Some(input) = user_input("1) Add service\n2) List services\n3) Remove service\n4) Check services\n5) Exit\n\n>> ") else { return; };
    
        match input.to_lowercase().as_str() {
            "1" => {println!("test1")},
            "2" => {println!("test2")},
            "3" => {println!("test3")},
            "4" => {println!("test4")},
            "5" => break,
            _ => println!("invalid number")
        }
    }
}

fn main() {
    main_menu();
}