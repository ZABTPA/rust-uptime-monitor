mod models;
use models::Service;
mod monitor;
mod services;
mod utils;

mod menu;
use menu::main_menu;

fn main() {
    let mut service: Vec<Service> = Vec::new();
    main_menu(&mut service);
}
