use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    process::exit,
};

use serde_json::Value;
use sha2::{Digest, Sha256};
#[derive(Debug)]
struct GitPaths {
    path: PathBuf,
    name: String,
}

fn initialize_mygit() -> [GitPaths; 4] {
    let cwd = env::current_dir().unwrap();
    let path = Path::new(&cwd).join("mygit/");
    let head = Path::new(&path).join("head/");
    let index = Path::new(&path).join("index/");
    let objects = Path::new(&path).join("objects/");
    let commits = Path::new(&path).join("commits/");
    if !path.exists() {
        match fs::create_dir(&path) {
            Ok(_) => {
                let path_list: [&PathBuf; 4] = [&head, &index, &objects, &commits];

                for pth in path_list {
                    fs::create_dir(pth).unwrap();
                }

                println!("New mygit initialized");
            }
            Err(e) => {
                println!("Error: {}", e);
                exit(1);
            }
        };
    }
    return [
        GitPaths {
            name: "Head".to_string(),
            path: head,
        },
        GitPaths {
            name: "Index".to_string(),
            path: index,
        },
        GitPaths {
            name: "Objects".to_string(),
            path: objects,
        },
        GitPaths {
            name: "Commits".to_string(),
            path: commits,
        },
    ];
}

fn read_file_and_create_hash(file_path: &String) -> String {
    let path = Path::new(file_path);
    let file = File::open(path).unwrap();
    let buff = BufReader::new(file);
    let mut hasher = Sha256::new();
    for line in buff.lines() {
        hasher.update(line.unwrap().as_bytes());
    }
    let hash = hasher.finalize();
    let hash_string = hash
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect::<String>();

    println!("{}", hash_string);
    hash_string
}

fn main() {
    let git_paths = initialize_mygit();
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Invalid usage");
        exit(0);
    }
    let file_path = &args[1];
    let object_path = git_paths.iter().find(|pth| pth.name == "Objects").unwrap();
    println!("{:?}", object_path);
    let index_path = git_paths.iter().find(|pth| pth.name == "Index").unwrap();

    if !index_path.path.join("index.json").exists() {
        File::create(index_path.path.join("index.json")).unwrap();
    }

    let hash_name = read_file_and_create_hash(file_path);
    if object_path.path.join(&hash_name).exists() {
        // to nothing
        return;
    }
    // after creating the file, add the content of the file into this - TODO
    File::create(object_path.path.join(&hash_name)).unwrap();
    let index_file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&index_path.path.join("index.json"))
        .unwrap();
    let buff = BufReader::new(&index_file);
    let mut json = String::from("");
    for line in buff.lines() {
        json.push_str(line.unwrap().as_str());
    }
    if json.is_empty() {
        json.push_str("{}");
    }
    let mut v: Value = serde_json::from_str(&json.as_str()).unwrap();
    v[file_path] = Value::String(hash_name);
    let json_str = v.to_string();
    println!("{}", json_str);
    index_file.write_all_at(json_str.as_bytes(), 0).unwrap();
}
