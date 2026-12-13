# MyGit

A simple Git-like version control system built from scratch using Rust.

MyGit is a learning project that explores the fundamentals of version control systems, including content hashing, object identification, staging changes, and commit management.

## Features

- **Repository initialization:** Creates the internal directory structure required to manage a repository.
- **Content hashing:** Uses SHA-256 to generate identifiers based on file contents.
- **Object identification:** Creates empty object files named after their corresponding content hashes.
- **Staging:** Maintains an index containing file paths and their corresponding hashes.
- **Commit management:** Records file paths, content hashes, commit messages, and timestamps.
- **Directory support:** Recursively processes files inside directories.
- **Gitignore support:** Reads `.gitignore` to identify files and directories to ignore.

## Getting Started

### Prerequisites

- Rust
- Cargo

### Installation

Clone the repository:

```bash
git clone https://github.com/anshal1/mygit
cd mygit
```

Build the project:

```bash
cargo build --release
```

## Usage

### 1. Initialize a repository

```bash
cargo run init
```

MyGit also automatically initializes its internal storage when executed for the first time in a project.

The following directory structure is created:

```text
mygit/
├── head/
├── index/
├── objects/
└── commits/
```

### 2. Add files

Add an individual file:

```bash
cargo run add src/main.rs
```

Add a directory:

```bash
cargo run  add src/
```

When adding a file, MyGit:

1. Reads the file contents.
2. Generates a SHA-256 hash of its contents.
3. Creates an empty object file identified by the generated hash.
4. Records the file path and hash in the staging index.

**Note:** Object files currently serve as placeholders. Storing actual file contents inside these objects is planned for a future release.

### 3. Commit changes

Commit staged changes:

```bash
cargo run commit "Initial commit"
```

MyGit records the following information for each staged file:

- File path
- Content hash
- Commit message
- Commit timestamp (UTC)

After a successful commit, the staging index is cleared.

### 4. Commit logs

```bash
cargo run log
```

Currently working on the feature to limit the no of logs printed on the console by using a user input.

## Internal Architecture

```text
mygit/
├── head/
│   └── head.txt
├── index/
│   └── index.json
├── objects/
│   └── <content-hash>
└── commits/
    └── commits.json
```

| Directory/File | Responsibility                                                 |
| -------------- | -------------------------------------------------------------- |
| `head/`        | Stores the latest commit message.                              |
| `index/`       | Stores staged file paths and hashes.                           |
| `objects/`     | Contains empty placeholder files identified by SHA-256 hashes. |
| `commits/`     | Stores commit metadata.                                        |

## Technologies

- **Rust** – Core implementation.
- **SHA-256** (`sha2`) – Content hashing.
- **Serde** (`serde`, `serde_json`) – Serialization and JSON storage.
- **same-file** – File path comparison.

## Project Goals

The goal of this project is to understand how version control systems work internally by implementing their fundamental concepts without relying on Git itself.

## Future Improvements

- Store actual file contents inside object files.
- Improve staging and commit management.
- Implement commit history (`log`).
- Implement file differences (`diff`).
- Implement checkout to restore previous versions.
- Implement branching and merging.
