mod models;
use models::{Service};
mod utils;
mod services;
mod monitor;

mod menu;
use menu::main_menu;



fn main() {
    let mut service: Vec<Service> = Vec::new();
    main_menu(&mut service);
}