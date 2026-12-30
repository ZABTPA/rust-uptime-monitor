mod models;
use models::Service;
mod monitor;
mod services;
mod utils;
mod storage;
use storage::load_services;

mod menu;
use menu::main_menu;

fn main() {
    let mut service: Vec<Service> = load_services();
    main_menu(&mut service);
}
