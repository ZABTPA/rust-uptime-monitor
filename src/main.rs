mod models;
// use models::Service;
mod monitor;
mod services;
mod utils;
mod storage;
use storage::load_services;

mod menu;
use menu::main_menu;

fn main() {
    let mut service = match load_services() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to load services: {e}");
            return;
        }
    };

    main_menu(&mut service);
}