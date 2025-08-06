mod command;
mod generator;

use command::Command;
use generator::generate_project_structure;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = Command::parse(&args);

    match command {
        Command::New { name } => generate_project_structure(&name),
        Command::Help => Command::print_help(),
    }
}
