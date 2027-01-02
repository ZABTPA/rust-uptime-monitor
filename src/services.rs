use crate::models::{Service, ServiceStatus};
use crate::utils::{clear, user_input};
use crate::storage::save_service;
use reqwest::Url;

pub fn add_service(service: &mut Vec<Service>) {
    clear();
    let Some(mut url) = user_input("Enter URL of service:\n>> ") else {
        return;
    };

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

    let Some(name) = user_input("\nEnter name of service:\n>> ") else {
        return;
    };

    if name.is_empty() {
        println!("name of service cant be empty.\n");
        return;
    }

    service.push(Service::new(name, url));
    
    if let Err(e) = save_service(service) {
        println!("{e}")
    };
}

pub fn remove_service(service: &mut Vec<Service>) {
    clear();
    if service.is_empty() {
        println!("Service  list is empty");
        return;
    }

    service_list(service);

    let Some(rm) = user_input("Choose service for remove:\n>> ") else {
        clear();
        return;
    };

    let Ok(num) = rm.parse::<usize>() else {
        clear();
        println!("Invalid number.");
        return;
    };

    let Some(idx) = num.checked_sub(1) else {
        clear();
        println!("Invalid number.");
        return;
    };

    let len = service.len();

    if idx >= len {
        clear();
        println!("Invalid number");
        return;
    }

    service.remove(idx);
    
    if let Err(e) = save_service(service) {
        println!("{e}")
    };
    
    clear();

    if service.is_empty() {
        clear();
        println!("Service is empty");
        return;
    }

    service_list(service);
}

pub fn service_list(service: &[Service]) {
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
            ServiceStatus::Unknown => "UNKNOWN",
        };

        let rtm_mark = match s.response_time_ms {
            Some(k) => format!("{k} ms"),
            None => "-".to_string(),
        };

        let code_mark = match s.http_code {
            Some(k) => format! {"{k}"},
            None => "HTTP-code not found".to_string(),
        };

        println!(
            "{}. {} | {} | {} | {} | {}",
            n + 1,
            s.name,
            s.url,
            code_mark,
            status_mark,
            rtm_mark
        )
    }
}
