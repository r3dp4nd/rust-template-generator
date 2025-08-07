mod command;
mod component;
mod generator;
mod service;
mod template;
mod utils;

use command::Command;
use component::generate_component;
use generator::generate_project_structure;
use service::generate_service;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = Command::parse(&args);

    match command {
        Command::New { name } => generate_project_structure(&name),
        Command::GenerateComponent { name } => generate_component(&name),
        Command::GenerateService { name } => generate_service(&name),
        Command::Help => Command::print_help(),
    }
}
