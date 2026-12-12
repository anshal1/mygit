mod actions;
mod commands;
use serde;
use std::{env, process::exit};

fn main() {
    let git_paths = actions::actions::actions::initialize_mygit();
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        println!("Invalid usage");
        exit(0);
    }
    let command = commands::commands::commands::parse_command(&args);
    match command {
        commands::commands::commands::Command::ADD => {
            actions::actions::actions::add_file(&args[2], &git_paths);
        }
        commands::commands::commands::Command::COMMIT => {
            actions::actions::actions::commit_changes(&args[2]);
        }
    }
}
