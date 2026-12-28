# 🔐 VaultX — Rust Password Manager

VaultX is a command-line password manager built with **Rust**. It provides an interactive terminal interface to manage credentials while practising Rust fundamentals, including structs, enums, vectors, hash maps, modules, pattern matching, and ownership.

## ✨ Features

- **Add Credentials** — Store passwords for different credential types.
- **View Credentials** — Display stored credentials.
- **Search Credentials** — Find credentials by type using a HashMap.
- **Update Credentials** — Update an existing credential.
- **Delete Credentials** — Remove stored credentials.
- **Interactive CLI** — Navigate through menus using Dialoguer.
- **Colored Output** — Display success and error messages with Console.

## 🛠️ Tech Stack

- **Language:** Rust
- **CLI Interface:** Dialoguer
- **Terminal Styling:** Console
- **Data Structures:** Vec and HashMap

## 📂 Project Structure

```text
password_manager/
├── src/
│   ├── main.rs
│   ├── credentials.rs
│   ├── menu.rs
│   └── matching_type.rs
├── Cargo.toml
└── README.md
```

## 🚀 Getting Started

### 1. Clone the repository

```bash
git clone https://github.com/sahil-kumar-ai/Simple-Rust-Game.git
```

### 2. Navigate to the project

```bash
cd Simple-Rust-Game/password_manager
```

### 3. Run the application

```bash
cargo run
```

## 📚 Rust Concepts Practised

- Structs and Enums
- Vector (`Vec`)
- HashMap
- Ownership and Borrowing
- Mutable and Immutable References
- Pattern Matching (`match`)
- Option and `Some` / `None`
- Modules and Code Organisation
- Error Handling
- Iterators and Loops

## ⚠️ Disclaimer

VaultX is currently a learning project. Credentials are stored in memory and are not encrypted. **Do not use it to store real passwords or sensitive information.**

## 👨‍💻 Author

**Sahil Kumar**

[GitHub](https://github.com/sahil-kumar-ai)
