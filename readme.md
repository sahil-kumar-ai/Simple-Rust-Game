# 🦀 Rust Projects

A collection of command-line games and applications built using **Rust**.

This repository contains projects developed while learning Rust, with a focus on understanding programming fundamentals, problem-solving, ownership, borrowing, data structures, database operations, and Rust's module system.

## 🎮 Games

| Game | Description | Status |
|---|---|---|
| [Guess The Number](./GuessTheNumber) | Guess the randomly generated number with interactive input and feedback. | Completed |
| [Tic-Tac-Toe](./Tic-Tac-Toe) | Two-player Tic-Tac-Toe with win detection, draw detection, score tracking, and interactive gameplay. | Completed |

## 🚀 Applications

| Project | Description | Status |
|---|---|---|
| [Library Management System](./library_management_system) | CLI-based library management system using SQLite for storing and managing book records. | Completed |
| [VaultX - Password Manager](./password_manager) | Interactive password manager with credential management and random password generation. | In Progress |
| [Temperature Converter](./tempreature_converter) | Interactive temperature converter supporting Celsius, Fahrenheit, and Kelvin. | Completed |

## 🛠️ Tech Stack

- **Language:** Rust
- **Package Manager:** Cargo
- **Database:** SQLite
- **Database Toolkit:** SQLx
- **Async Runtime:** Tokio
- **CLI Interaction:** Dialoguer
- **Terminal Styling:** Console
- **Random Number Generation:** Rand

## 📁 Repository Structure

```text
Simple-Rust-Game/
│
├── GuessTheNumber/
│   ├── Cargo.toml
│   └── src/
│
├── Tic-Tac-Toe/
│   ├── Cargo.toml
│   └── src/
│
├── library_management_system/
│   ├── Cargo.toml
│   ├── library.db
│   └── src/
│
├── password_manager/
│   ├── Cargo.toml
│   ├── README.md
│   └── src/
│
├── tempreature_converter/
│   ├── Cargo.toml
│   ├── readme.md
│   └── src/
│
└── readme.md
```

Each project is maintained as an independent Cargo project with its own dependencies and configuration.

## 🚀 Getting Started

### Prerequisites

Install Rust and Cargo:

https://www.rust-lang.org/tools/install

Verify the installation:

```bash
rustc --version
cargo --version
```

### Clone the repository

```bash
git clone https://github.com/sahil-kumar-ai/Simple-Rust-Game.git
```

### Navigate to a project

For example, to run Tic-Tac-Toe:

```bash
cd Simple-Rust-Game/Tic-Tac-Toe
```

### Run the project

```bash
cargo run
```

For other projects, navigate to their respective directories and run the same command.

## 📚 Learning Goals

This repository is a practical way to explore Rust through building projects.

Concepts explored include:

- Variables and mutability
- Data types and control flow
- Functions and methods
- Structs and enums
- Ownership and borrowing
- References and mutable references
- Arrays, vectors, and HashMaps
- Iterators and pattern matching
- Modules and visibility
- Error handling with `Option` and `Result`
- File handling and database operations
- Asynchronous programming
- External crates and Cargo

## 🔮 Future Plans

More Rust games and applications will be added as I continue learning the language.

## 👨‍💻 Author

**Sahil Kumar**

[GitHub Profile](https://github.com/sahil-kumar-ai)

---

Built with Rust 🦀