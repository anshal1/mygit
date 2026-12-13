mod actions;
mod commands;
mod utils;
use std::{env, process::exit};

use crate::actions::actions::actions::{initialize_mygit, read_log};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Invalid Usage");
        exit(0);
    }
    let command = commands::commands::commands::parse_command(&args);
    match command {
        commands::commands::commands::Command::ADD => {
            let git_paths = actions::actions::actions::initialize_mygit();
            actions::actions::actions::add_file(&args[2], &git_paths);
        }
        commands::commands::commands::Command::COMMIT => {
            actions::actions::actions::initialize_mygit();
            actions::actions::actions::commit_changes(&args[2]);
        }
        commands::commands::commands::Command::INIT => {
            initialize_mygit();
        }
        commands::commands::commands::Command::LOG => {
            read_log(0);
        }
    }
}
