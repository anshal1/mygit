pub mod commands {
    use std::process::exit;

    pub enum Command {
        ADD,
        COMMIT,
        INIT,
        LOG,
    }

    pub fn parse_command(cmd: &Vec<String>) -> Command {
        let command = &cmd[1];
        match command.to_lowercase().as_str() {
            "add" => {
                if cmd.len() != 3 {
                    println!("Invalid Usage");
                    exit(0)
                }
                let command_input = &cmd[2];
                if command_input.is_empty() {
                    println!("Add command requires a file path");
                    exit(0);
                }
                return Command::ADD;
            }
            "commit" => {
                if cmd.len() != 3 {
                    println!("Invalid Usage");
                    exit(0)
                }
                let command_input = &cmd[2];
                if command_input.is_empty() {
                    println!("Commit command requires a commit message");
                    exit(0);
                }
                return Command::COMMIT;
            }
            "init" => {
                return Command::INIT;
            }
            "log" => {
                return Command::LOG;
            }
            _ => {
                println!("Unknown command: {}", command);
                exit(0);
            }
        }
    }
}
