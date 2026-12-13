pub mod actions {
    use std::{
        collections::HashMap,
        env,
        fs::{self, File, OpenOptions},
        io::{BufRead, BufReader, Write},
        os::unix::fs::FileExt,
        path::{Path, PathBuf},
        process::exit,
    };

    use same_file::is_same_file;
    use serde::{Deserialize, Serialize};
    use serde_json::Value;
    use sha2::{Digest, Sha256};

    use crate::utils::{format_log, paginated_log_reader, utc_date_time};

    #[derive(Debug)]
    pub struct GitPaths {
        pub path: PathBuf,
        pub name: String,
    }
    #[derive(Deserialize, Serialize, Debug)]
    pub struct CommitVal {
        pub path: String,
        pub hash: String,
        pub commit_message: String,
        pub date: String,
    }

    #[derive(Deserialize, Serialize, Debug)]
    pub struct Commit {
        pub commits: Vec<CommitVal>,
    }

    pub fn initialize_mygit() -> [GitPaths; 4] {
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

    fn read_gitignore() -> Vec<String> {
        let cwd = env::current_dir().unwrap();
        let mut content: Vec<String> = vec![];
        let file: File = match File::open(cwd.join(".gitignore")) {
            Ok(f) => f,
            Err(_) => {
                println!(
                    ".gitignore file not found, it's recommended to create one even if its empty"
                );
                return content;
            }
        };
        let buf = BufReader::new(file);
        for line in buf.lines() {
            let line = line.unwrap();
            content.push(line);
        }
        content
    }
    fn compare_path(gitignore_paths: &Vec<String>, path: &PathBuf) -> bool {
        let cwd = env::current_dir().unwrap();
        let ignore = gitignore_paths.iter().find(|pth| {
            let ignore_path = if pth.starts_with("/") {
                cwd.join(pth.replacen("/", "", 1))
            } else {
                cwd.join(pth)
            };
            is_same_file(ignore_path, path).unwrap()
        });
        if let Some(_) = ignore { true } else { false }
        // todo!()
    }

    pub fn read_file_and_create_hash(file_path: &PathBuf) -> (String, Vec<u8>) {
        let content = fs::read(file_path).unwrap();
        let hash = Sha256::digest(&content);
        let hash_string = hash
            .iter()
            .map(|byte| format!("{:02x}", byte))
            .collect::<String>();
        (hash_string, content)
    }

    pub fn add_file(file_path: &String, git_paths: &[GitPaths; 4]) {
        if file_path.is_empty() {
            return;
        }
        let gitignore_paths = &read_gitignore();
        let object_path = git_paths.iter().find(|pth| pth.name == "Objects").unwrap();
        let index_path = git_paths.iter().find(|pth| pth.name == "Index").unwrap();

        if !index_path.path.join("index.json").exists() {
            File::create(index_path.path.join("index.json")).unwrap();
        }
        let cwd = env::current_dir().unwrap();
        let path = cwd.join(file_path);
        if compare_path(gitignore_paths, &path) {
            println!("Ignoring this directory/file: {:?}", path);
            return;
        }
        if path.is_dir() {
            for entry in path.read_dir().expect("") {
                if let Ok(entry) = entry {
                    add_file(
                        &String::from(path.join(entry.file_name()).to_str().unwrap()),
                        git_paths,
                    );
                }
            }
            return;
        }
        let (hash_name, content) = read_file_and_create_hash(&path);
        if object_path.path.join(&hash_name).exists() {
            // to nothing
            return;
        }
        // after creating the file, add the content of the file into this - TODO
        match File::create(object_path.path.join(&hash_name)) {
            Ok(mut file) => {
                if let Err(e) = file.write(&content) {
                    println!("Unable to write the content to the object file: {}", e)
                }
            }
            Err(_) => {
                println!("Unable to create the object file at path: {:?}", path);
                exit(0);
            }
        };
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
        v[path.to_str().unwrap()] = Value::String(hash_name);
        let json_str = v.to_string();
        index_file.write_all_at(json_str.as_bytes(), 0).unwrap();
    }

    pub fn commit_changes(commit_message: &String) {
        let git_paths = initialize_mygit();
        let index_path = git_paths.iter().find(|pth| pth.name == "Index").unwrap();
        let commit_path = git_paths.iter().find(|pth| pth.name == "Commits").unwrap();
        if !commit_path.path.join("commits.json").exists() {
            File::create(commit_path.path.join("commits.json")).unwrap();
        }
        let mut json_str = String::new();
        let index_file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(index_path.path.join("index.json"))
            .unwrap();
        let buff = BufReader::new(&index_file);
        for line in buff.lines() {
            json_str.push_str(line.unwrap().as_str());
        }
        if json_str.is_empty() {
            json_str.push_str("{}");
        }
        let index: HashMap<String, String> = serde_json::from_str(json_str.as_str()).unwrap();
        if index.keys().len() == 0 {
            println!("Noting to commit");
            exit(0);
        }

        let mut commit_json_str = String::new();
        let commit_file = OpenOptions::new()
            .write(true)
            .read(true)
            .open(commit_path.path.join("commits.json"))
            .unwrap();
        let buff = BufReader::new(&commit_file);
        for line in buff.lines() {
            commit_json_str.push_str(line.unwrap().as_str());
        }
        if commit_json_str.is_empty() {
            commit_json_str.push_str("{\"commits\":[]}");
        }
        let mut commits: Commit = serde_json::from_str(commit_json_str.as_str()).unwrap();
        for key in index.keys() {
            commits.commits.push(CommitVal {
                path: String::from(key),
                hash: String::from(&index[key]),
                commit_message: String::from(commit_message),
                date: utc_date_time().to_string(),
            });
        }
        match commit_file.write_all_at(serde_json::to_string(&commits).unwrap().as_bytes(), 0) {
            Ok(_) => {
                index_file.set_len(0).unwrap();
                let head = git_paths.iter().find(|pth| pth.name == "Head").unwrap();
                let mut head_file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .open(head.path.join("head.txt"))
                    .unwrap();
                match head_file.set_len(0) {
                    Ok(_) => head_file.write_all(commit_message.as_bytes()).unwrap(),
                    Err(e) => {
                        println!("{}", e);
                        exit(0);
                    }
                };
            }
            Err(e) => {
                println!("{}", e);
                exit(0);
            }
        };
    }
    pub fn read_log(limit: usize) {
        let log_path = env::current_dir()
            .unwrap()
            .join("mygit/commits/commits.json");
        if !log_path.exists() {
            println!("No commits found");
            exit(0)
        }
        let logs = paginated_log_reader(log_path, limit);
        for log in logs {
            println!("{}", format_log(&log))
        }
    }
}
