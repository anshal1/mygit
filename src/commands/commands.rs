pub mod commands {
    use std::process::exit;

    pub enum Command {
        ADD,
        COMMIT,
    }

    pub fn parse_command(cmd: &Vec<String>) -> Command {
        let command = &cmd[1];
        let command_input = &cmd[2];
        match command.to_lowercase().as_str() {
            "add" => {
                if command_input.is_empty() {
                    println!("Add command requires a file path");
                    exit(0);
                }
                return Command::ADD;
            }
            "commit" => {
                if command_input.is_empty() {
                    println!("Commit command requires a commit message");
                    exit(0);
                }
                return Command::COMMIT;
            }
            _ => {
                println!("Unknown command: {}", command);
                exit(0);
            }
        }
    }
}
