# 🔐 VaultX — Personal Password Manager

**VaultX** is a command-line password manager built with Rust. It allows users to manage their credentials directly from the terminal through an interactive menu-driven interface.

The project focuses on practising Rust fundamentals, including structs, enums, modules, vectors, hash maps, ownership, borrowing, and error handling.

## ✨ Features

- **Add Credentials** — Store passwords for different credential types, such as Instagram, Google, bank accounts, and UPI PINs.
- **View Credentials** — Display all stored credentials.
- **Search Credentials** — Find a credential by its type.
- **Update Credentials** — Update an existing credential.
- **Delete Credentials** — Remove a stored credential.
- **Random Password Generator** — Generate random passwords using lowercase letters, uppercase letters, numbers, and special characters.
- **Interactive CLI** — Navigate through menus using keyboard controls.
- **Colored Terminal Output** — A cleaner terminal experience using styled text and prompts.
- **Custom Credential Types** — Add credentials under custom categories.

## 🛠️ Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core programming language |
| Dialoguer | Interactive terminal menus and input |
| Console | Terminal styling and colors |
| HashMap | Fast credential lookup |
| Vec | Managing credential records |
| Rand | Random password generation |

## 📁 Project Structure

```text
password_manager/
│
├── src/
│   ├── main.rs
│   ├── credentials.rs
│   ├── menu.rs
│   └── matching_type.rs
│
├── Cargo.toml
├── Cargo.lock
└── README.md
```

### Module Overview

- **`main.rs`** — Application entry point and main menu loop.
- **`credentials.rs`** — Credential management operations, including adding, viewing, searching, updating, deleting, and generating passwords.
- **`menu.rs`** — Interactive terminal menus and user input.
- **`matching_type.rs`** — Handles credential type matching and conversion.

## 🚀 Getting Started

### Prerequisites

Make sure you have Rust and Cargo installed.

Check your installation:

```bash
rustc --version
cargo --version
```

If Rust is not installed, get it from [rustup.rs](https://rustup.rs/).

### Installation

**1. Clone the repository**

```bash
git clone https://github.com/sahil-kumar-ai/Simple-Rust-Game.git
```

**2. Navigate to the project directory**

```bash
cd Simple-Rust-Game/password_manager
```

**3. Run the application**

```bash
cargo run
```

## 💻 Usage

After running the application, you will be greeted with the VaultX interactive menu.

You can navigate through the available operations:

```text
╔══════════════════════════════════════════╗
║                  VAULTX                  ║
║          PERSONAL PASSWORD VAULT         ║
╚══════════════════════════════════════════╝

> [+] Add Credential
  [=] View All Credentials
  [?] Search Credential
  [~] Update Credential
  [-] Delete Credential
  [*] Generate Password
  [x] Exit
```

Select an operation and follow the prompts displayed in the terminal.

## 🧠 Rust Concepts Practiced

This project is being developed while learning Rust, with an emphasis on applying language fundamentals through a practical application.

Concepts explored include:

- **Structs and Enums** — Modelling credentials and menu options.
- **Vectors (`Vec<T>`)** — Storing collections of credential records.
- **HashMaps (`HashMap<K, V>`)** — Storing and retrieving credentials using keys.
- **Ownership and Borrowing** — Managing data safely across functions.
- **References** — Passing data without unnecessary ownership transfers.
- **Pattern Matching** — Handling enums, `Option`, and different operation outcomes.
- **Modules** — Organizing code into separate files.
- **Functions** — Breaking application logic into reusable operations.
- **Loops and Control Flow** — Building the interactive application flow.
- **Error Handling** — Working with `Option` and `Result`.
- **External Crates** — Integrating libraries from the Rust ecosystem.

## ⚠️ Disclaimer

VaultX is an educational project built to practise Rust programming.

Credentials are currently stored in memory and are not protected by persistent encryption. Do not use this project to store real or sensitive passwords.

## 👨‍💻 Author

**Sahil Kumar**

- GitHub: [@sahil-kumar-ai](https://github.com/sahil-kumar-ai)

---

*Built with Rust 🦀 as a hands-on learning project.*