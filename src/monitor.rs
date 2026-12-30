use crate::models::{Service, ServiceStatus};
use crate::utils::{clear};
use crate::services::{service_list};

use reqwest::blocking::Client;
use std::time::{Duration, Instant};


pub fn check_services(service: &mut Vec<Service>) {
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