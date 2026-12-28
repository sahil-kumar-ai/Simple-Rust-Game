# 🔐 Rust Password Manager

A simple, interactive command-line password manager built with **Rust**. The project focuses on practicing Rust fundamentals, including structs, enums, modules, vectors, HashMaps, ownership, borrowing, and pattern matching.

## ✨ Features

- **Add Credentials** – Store passwords for different account types.
- **View All Credentials** – Display all stored credentials.
- **Search Credentials** – Find a password using its credential type.
- **Update Credentials** – Update an existing password without creating a duplicate.
- **Custom Credential Types** – Add credentials under custom categories using `Other(String)`.
- **Interactive CLI** – Navigate through the application using a menu-based interface.

## 📂 Supported Credential Types

The application currently supports:

- Instagram
- Google
- Bank Account
- UPI PIN
- Other (Custom credential type)

## 🛠️ Tech Stack

- **Language:** Rust
- **Standard Library:**
  - `std::collections::HashMap`
  - `std::io`
  - `Vec<T>`
- **Data Structures:** Structs, Enums, Vectors, HashMaps

## 📁 Project Structure

```text
password-manager/
│
├── src/
│   ├── main.rs
│   ├── credentials.rs
│   ├── menu.rs
│   └── matching_type.rs
│
├── Cargo.toml
└── README.md
```

## 🚀 Getting Started

### 1. Clone the Repository

```bash
git clone https://github.com/sahil-kumar-ai/Simple-Rust-Game/tree/main/password_manager
cd password-manager
```

### 2. Run the Project

```bash
cargo run
```

## 💻 How It Works

The application uses a `HashMap<String, String>` to associate credential types with their passwords.

For example:

```rust
{
    "Instagram": "password123",
    "Google": "mypassword456",
    "UPI PIN": "123456"
}
```

The `Credential` struct represents an individual credential:

```rust
pub struct Credential {
    pub password: String,
    pub credential_type: Credential_Type,
}
```

An enum defines the supported credential categories:

```rust
pub enum Credential_Type {
    Instagram,
    Google,
    Bank_Account,
    UPI_PIN,
    Other(String),
    exit,
}
```

## 📚 Concepts Practiced

This project is part of my Rust learning journey and helps reinforce:

- Structs and Enums
- Modules and Code Organization
- Ownership and Borrowing
- References and Mutable References
- Pattern Matching (`match`)
- Vectors (`Vec<T>`)
- HashMaps (`HashMap<K, V>`)
- Working with User Input
- Functions and Associated Functions

## ⚠️ Current Limitations

- Credentials are stored in memory and disappear when the application exits.
- Passwords are stored as plain text.
- No encryption or authentication is implemented yet.
- The application is currently designed for a single user.

**Note:** This project is currently a learning implementation, not a production-ready password manager. Avoid entering real passwords or sensitive credentials.

---

**Built with Rust 🦀**

*A hands-on project to explore Rust through practical application development.*