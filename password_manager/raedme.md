# VaultX 🔐

A terminal-based credential manager built with **Rust**. VaultX allows users to add, organize, view, and search credentials through an interactive command-line interface.

This project is being developed as a hands-on Rust learning project, focusing on fundamental concepts such as structs, enums, vectors, HashMaps, ownership, borrowing, and modules.

## Features

- **Add Credentials** – Store passwords under different credential categories.
- **Credential Categories** – Choose from predefined categories:
  - Instagram
  - Google
  - Bank Account
  - UPI PIN
  - Other (custom category)
- **View Credentials** – Display all stored credentials.
- **Search Credentials** – Retrieve a password by selecting its credential category.
- **Interactive Menu** – Navigate through the application using a terminal-based menu.
- **In-Memory Storage** – Uses Rust's `Vec` and `HashMap` to manage credentials during runtime.

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core programming language |
| Dialoguer | Interactive terminal menus |
| Console | Terminal styling |
| HashMap | Credential lookup |
| Vec | Credential collection |

## Project Structure

```text
VaultX/
├── src/
│   ├── main.rs
│   ├── credentials.rs
│   ├── menu.rs
│   └── matching_type.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## Getting Started

### Prerequisites

- Rust installed
- Cargo package manager

### Installation

Clone the repository:

```bash
git clone https://github.com/sahil-kumar-ai/Simple-Rust-Game/tree/main/password_manager
cd VaultX
```

Run the application:

```bash
cargo run
```

## How It Works

1. Launch VaultX.
2. Select an operation from the interactive menu.
3. Choose a credential category.
4. Enter the password when adding a credential.
5. Search for stored passwords by selecting their category.

Credentials are currently stored in memory using a `Vec<Credential>` and a `HashMap<String, String>`. They are lost when the application exits.

## Rust Concepts Practiced

- Structs and Enums
- Vectors (`Vec<T>`)
- HashMaps (`HashMap<K, V>`)
- Ownership and Borrowing
- Pattern Matching (`match`)
- Modules and Code Organization
- Functions and Methods
- Option and `match` for handling missing values
- User Input Handling

## Planned Features

- Update existing credentials.
- Delete credentials.
- Password generator.
- Persistent storage using a database.
- Password encryption and secure credential management.

## Security Notice

**VaultX is currently a learning project, not a production-ready password manager.**

Passwords are stored in plaintext and are not encrypted. Do not use real passwords or sensitive credentials with the current version.

## Project Status

**Work in Progress 🚧**

Built while learning Rust, with more features and security improvements planned.