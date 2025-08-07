pub enum Command {
    New { name: String },
    GenerateComponent { name: String },
    GenerateService { name: String },
    Help,
}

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
            "generate" => {
                if args.len() < 4 {
                    println!("Usage: generate component <name>");
                    return Command::Help;
                }

                match args[2].as_str() {
                    "component" => Command::GenerateComponent {
                        name: args[3].clone(),
                    },
                    "service" => Command::GenerateService {
                        name: args[3].clone(),
                    },
                    _ => {
                        println!("Unsupported generation type: {}", args[3]);
                        Command::Help
                    }
                }
            }
            _ => Command::Help,
        }
    }
    pub fn print_help() {
        println!("Uso:");
        println!("  rust-cli-project new <name>                Create a new project");
        println!("  rust-cli-project generate component <name> Create a new component");
    }
}
