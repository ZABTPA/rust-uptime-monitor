use std::{io::{self, Write}};
use reqwest::blocking::Client;
use std::time::{Duration, Instant};
use reqwest::Url;

enum ServiceStatus {
    Unknown,
    Online,
    Unhealthy,
    Offline,
}


struct Service {
    name: String,
    url: String,
    status: ServiceStatus,
    http_code: Option<u16>,
    response_time_ms: Option<u128>,
}


impl Service {
    fn new(name: String, url: String,) -> Self {
        Self { name, url, status: ServiceStatus::Unknown, http_code: None, response_time_ms: None}
    }
}

//clear screen
fn clear() {
    clearscreen::clear().expect("screen cant be cleared")
}

//user_input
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
            "2" => service_list(service),
            "3" => remove_service(service),
            "4" => check_services(service),
            "5" => break,
            _ => println!("invalid number")
        }
    }
}

fn add_service(service: &mut Vec<Service>) {
    clear();
    let  Some( mut url) = user_input("Enter URL of service:\n>> ") else { return; };

    if url.is_empty() {
        println!("URL cant be empty.\n");
        return;
    }

    if !url.contains("://") {
        url = format!("https://{url}")
    }

    if !(url.starts_with("https://") || url.starts_with("http://")) {
        println!("Invalid protocol");
        return;
    }

    let Ok(parsed_url) = Url::parse(&url) else {
        println!("Invalid URL");
        return;
    };
// Url::parse() — разбирает строку на составляющие URL.
// Возвращает Result<Url, ParseError>.
// Не отправляет сетевой запрос и не проверяет существование домена.

    let url = parsed_url.to_string();

    let Some(name) = user_input("\nEnter name of service:\n>> ") else { return; };

    if name.is_empty() {
        println!("name of service cant be empty.\n");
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
            ServiceStatus::Online => "ONLINE",
            ServiceStatus::Unhealthy => "UNHEALTHY",
            ServiceStatus::Offline => "OFFLINE",
            ServiceStatus::Unknown => "UNKNOWN"
        };

        let rtm_mark = match s.response_time_ms {
            Some(k) => format!("{k} ms"),
            None => "-".to_string()
        };

        let code_mark = match s.http_code {
            Some(k) => format!{"{k}"},
            None => "HTTP-code not found".to_string()
        };

        println!("{}. {} | {} | {} | {} | {}", n+1, s.name, s.url, code_mark, status_mark, rtm_mark)
    }
}

fn remove_service(service: &mut Vec<Service>) {
    clear();
    if service.is_empty() {
        println!("Service  list is empty");
        return;
    }

    service_list(service);
    
    let Some(rm) = user_input("Choose service for remove:\n>> ") else { return; };

    let Ok(num) = rm.parse::<usize>() else {
        println!("Invalid number.");
        return;
    };

    let Some(idx) = num.checked_sub(1) else {
        println!("Invalid number.");
        return;
    };

    let len = service.len();

    if idx >= len {
        println!("Invalid number");
        return;
    }

    service.remove(idx);
    clear();
    
    if service.is_empty() {
        println!("Service is empty");
        return;
    } 

    service_list(service);
}

fn check_services(service: &mut Vec<Service>) {
    clear();
    if service.is_empty() {
        println!("service list is empty");
        return;
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("Failed to create HTTP client");

    for s in service.iter_mut() {
        let start = Instant::now();
        let response = client.get(s.url.as_str()).send();
        let finish = start.elapsed();

        match response {
            Ok(res) => {
                if res.status().is_success() {
                    s.status = ServiceStatus::Online;
                } else {
                    s.status = ServiceStatus::Unhealthy;
                }

                s.http_code = Some(res.status().as_u16());
                s.response_time_ms = Some(finish.as_millis());
            }
            Err(_) => {
                s.status = ServiceStatus::Offline;
                s.http_code = None;
                s.response_time_ms = None;
            }
        }
    }
    service_list(service);

}

fn main() {
    let mut service: Vec<Service> = Vec::new();
    main_menu(&mut service);
}