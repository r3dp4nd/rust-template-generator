pub enum Command {
    New { name: String },
    Help,
}

impl Command {}

impl Command {
    pub fn parse(args: &[String]) -> Self {
        if args.len() < 2 {
            return Command::Help;
        }

        match args[1].as_str() {
            "new" => {
                if args.len() < 3 {
                    println!("Missing project name");
                    return Command::Help;
                }
                Command::New {
                    name: args[2].clone(),
                }
            }
            _ => Command::Help,
        }
    }
    pub fn print_help() {
        println!("Uso:");
        println!("  rust-cli-components <name>  - Create a new component")
    }
}
