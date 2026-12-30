use serde::{Serialize, Deserialize};

pub enum ServiceStatus {
    Unknown,
    Online,
    Unhealthy,
    Offline,
}

pub struct Service {
    pub name: String,
    pub url: String,
    pub status: ServiceStatus,
    pub http_code: Option<u16>,
    pub response_time_ms: Option<u128>,
}

#[derive(Serialize, Deserialize)]
pub struct ServiceConfig {
    pub name: String,
    pub url: String
}

impl Service {
    pub fn new(name: String, url: String) -> Self {
        Self {
            name,
            url,
            status: ServiceStatus::Unknown,
            http_code: None,
            response_time_ms: None,
        }
    }
}
