
# VaultX 🔐

**VaultX** is a command-line credential manager built with Rust. It is designed to help users manage different types of credentials through an interactive terminal interface.

The project is also a hands-on way to learn Rust fundamentals, including structs, enums, vectors, modules, ownership, borrowing, and pattern matching.

## Features

- **Add Credentials** – Add credentials by selecting their type.
- **Custom Credential Types** – Support for custom credential categories.
- **View Credentials** – Display saved credentials.
- **Interactive CLI** – Navigate through options using a terminal menu.
- **Modular Structure** – Organized code using separate Rust modules.

### Planned Features

- Search credentials.
- Update existing credentials.
- Delete credentials.
- Generate secure passwords.
- Persistent storage.
- Encrypted credential storage.

## Tech Stack

- **Language:** Rust
- **CLI Interface:** Dialoguer
- **Terminal Styling:** Console

## Project Structure

```text
VaultX/
├── src/
│   ├── main.rs
│   ├── credentials.rs
│   ├── menu.rs
│   └── matching_type.rs
├── Cargo.toml
└── README.md
```

## Getting Started

### 1. Clone the repository

```bash
git clone <your-repository-url>
cd VaultX
```

### 2. Run the project

```bash
cargo run
```

## Learning Goals

This project focuses on practicing:

- Structs and Enums
- Vectors and Collections
- Ownership and Borrowing
- Pattern Matching
- Modules and Code Organization
- User Input Handling
- Error Handling

## Security Notice

VaultX is currently a learning project. Do not use it to store real passwords or sensitive credentials.

Future versions will focus on secure encryption and persistent storage.

## Project Status

**Work in Progress 🚧**

VaultX is actively being developed as a Rust learning project.
