pub mod actions {
    use std::{
        collections::HashMap,
        env,
        fs::{self, File, OpenOptions},
        io::{BufRead, BufReader},
        os::unix::fs::FileExt,
        path::{Path, PathBuf},
        process::exit,
    };

    use serde::{Deserialize, Serialize};
    use serde_json::Value;
    use sha2::{Digest, Sha256};

    #[derive(Debug)]
    pub struct GitPaths {
        pub path: PathBuf,
        pub name: String,
    }
    #[derive(Deserialize, Serialize, Debug)]
    pub struct CommitVal {
        path: String,
        hash: String,
        commit_message: String,
        date: String,
    }

    #[derive(Deserialize, Serialize, Debug)]
    pub struct Commit {
        commits: Vec<CommitVal>,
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

    pub fn read_file_and_create_hash(file_path: &String) -> String {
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
        hash_string
    }

    pub fn add_file(file_path: &String, git_paths: &[GitPaths; 4]) {
        let object_path = git_paths.iter().find(|pth| pth.name == "Objects").unwrap();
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
                date: "100".to_string(),
            });
        }
        match commit_file.write_all_at(serde_json::to_string(&commits).unwrap().as_bytes(), 0) {
            Ok(_) => index_file.set_len(0).unwrap(),
            Err(e) => {}
        };
    }
}
