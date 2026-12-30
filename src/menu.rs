use crate::models::Service;
use crate::monitor::check_services;
use crate::services::{add_service, remove_service, service_list};
use crate::utils::user_input;

pub fn main_menu(service: &mut Vec<Service>) {
    loop {
        check_services(service);
        println!("\n=== UPTIME MONITOR ===\n");
        let Some(input) = user_input(
            "1) Add service\n2) List services\n3) Remove service\n4) Check services\n5) Exit\n\n>> ",
        ) else {
            return;
        };

        match input.as_str() {
            "1" => add_service(service),
            "2" => service_list(service),
            "3" => remove_service(service),
            "4" => check_services(service),
            "5" => break,
            _ => println!("invalid number"),
        }
    }
}
