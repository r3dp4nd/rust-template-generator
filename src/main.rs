mod command;
mod component;
mod generator;
mod template;

use crate::component::generate_component;
use command::Command;
use generator::generate_project_structure;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = Command::parse(&args);

    match command {
        Command::New { name } => generate_project_structure(&name),
        Command::GenerateComponent { name } => generate_component(&name),
        Command::Help => Command::print_help(),
    }
}
