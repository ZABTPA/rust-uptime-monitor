use std::io::{self, Write};

struct Service {
    name: String,
    url: String,
    status: Option<bool>,
    response_time_ms: Option<u128>,
}

impl Service {
    fn new(name: String, url: String,) -> Self {
        Self { name, url, status: None, response_time_ms: None }
    }
}

//clear screen
fn clear() {
    clearscreen::clear().expect("screen cant be cleared")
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

fn main_menu(service: &mut Vec<Service>) {
    loop {
        println!("\n=== UPTIME MONITOR ===\n");
        let Some(input) = user_input("1) Add service\n2) List services\n3) Remove service\n4) Check services\n5) Exit\n\n>> ") else { return; };
    
        match input.as_str() {
            "1" => add_service(service),
            "2" => {println!("test2")},
            "3" => {println!("test3")},
            "4" => {println!("test4")},
            "5" => break,
            _ => println!("invalid number")
        }
    }
}

fn add_service(service: &mut Vec<Service>) {
    clear();
    let Some(url) = user_input("Enter URL of service:\n>> ") else { return; };

    if url.is_empty() {
        println!("URL cant be empty.\n");
        return;
    }

    let Some(name) = user_input("\nEnter name of service:\n>> ") else { return; };

    if name.is_empty() {
        println!("name of servece cant be empty.\n");
        return;
    }

    service.push(Service::new(name, url));
}

fn service_list(service: &[Service]) {
    clear();
    if service.is_empty() {
        println!("Service list is empty");
        return;
    }

    for (n, s) in service.iter().enumerate() {
        
        let status_mark = match s.status {
            Some(k) => format!("{k}"),
            None => "UNKNOW".to_string()
        };

        let rtm_mark = match s.response_time_ms {
            Some(k) => format!("{k}"),
            None => "-".to_string()
        };

        println!("{}. {} | {} | {} | {}", n+1, s.name, s.url, status_mark, rtm_mark)
    }
}

fn main() {
    let mut service: Vec<Service> = Vec::new();
    main_menu(&mut service);
}