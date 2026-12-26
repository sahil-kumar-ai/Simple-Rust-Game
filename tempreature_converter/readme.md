# 🌡️ Temperature Converter in Rust

A simple interactive command-line temperature converter built using **Rust** and the [`dialoguer`](https://crates.io/crates/dialoguer) crate.

The application allows users to convert temperatures between Celsius, Fahrenheit, and Kelvin through an interactive terminal menu.

---

## ✨ Features

- Interactive terminal menus using `dialoguer`.
- Supports Celsius (°C), Fahrenheit (°F), and Kelvin (K).
- Converts temperatures between all three units.
- Supports multiple consecutive conversions.
- Allows users to exit through the menu.
- Uses Rust enums, structs, methods, and pattern matching.

---

## 🛠️ Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core programming language |
| Cargo | Project and dependency management |
| Dialoguer | Interactive terminal menus |
| Standard Library | Input/output operations |

---

## 📁 Project Structure

```text
temperature-converter/
│
├── src/
│   └── main.rs
│
├── Cargo.toml
├── Cargo.lock
└── README.md
```

---

## 🚀 Getting Started

### Prerequisites

Install Rust and Cargo from [rustup.rs](https://rustup.rs/).

Verify the installation:

```bash
rustc --version
cargo --version
```

### 1. Clone the repository

```bash
git clone https://github.com/sahil-kumar-ai/Simple-Rust-Game/tree/main/tempreature_converter
```

### 2. Navigate to the project

```bash
cd temperature-converter
```

### 3. Build the project

```bash
cargo build
```

### 4. Run the application

```bash
cargo run
```

---

## 🧠 How It Works

The application follows a simple workflow:

1. The user selects an initial temperature unit.
2. The user enters a temperature value.
3. A `Temperature` struct stores the value and its unit.
4. The user selects the target temperature unit.
5. The corresponding conversion method calculates the new value.
6. The program updates the temperature and continues until the user exits.

### Application Flowchart

```mermaid
flowchart TD
    A([Start]) --> B["Choose Initial Unit"]
    B --> C{"Exit Selected?"}
    C -->|Yes| Z([Exit])
    C -->|No| D["Enter Temperature"]
    D --> E["Create Temperature Struct"]
    E --> F["Display Current Temperature"]
    F --> G["Choose Target Unit"]
    G --> H{"Selected Unit"}
    H -->|Celsius| I["convert_to_celsius()"]
    H -->|Fahrenheit| J["convert_to_fahrenheit()"]
    H -->|Kelvin| K["convert_to_kelvin()"]
    H -->|Exit| Z
    I --> L["Update Temperature Value"]
    J --> L
    K --> L
    L --> M["Display Converted Temperature"]
    M --> G
```

---

## 🔄 Temperature Conversion Logic

The application uses three separate methods to perform temperature conversions.

### Conversion Architecture

```mermaid
flowchart TD
    A["Temperature Struct"] --> B{"Current Unit"}
    B -->|Celsius| C["Celsius Value"]
    B -->|Fahrenheit| D["Fahrenheit Value"]
    B -->|Kelvin| E["Kelvin Value"]
    C --> F["Target Conversion Method"]
    D --> F
    E --> F
    F --> G{"Target Unit"}
    G -->|Celsius| H["convert_to_celsius()"]
    G -->|Fahrenheit| I["convert_to_fahrenheit()"]
    G -->|Kelvin| J["convert_to_kelvin()"]
    H --> K["Converted Value"]
    I --> K
    J --> K
```

### Conversion Formulas

| Conversion | Formula |
|---|---|
| Celsius → Fahrenheit | `(C × 9/5) + 32` |
| Celsius → Kelvin | `C + 273.15` |
| Fahrenheit → Celsius | `(F - 32) × 5/9` |
| Fahrenheit → Kelvin | `(F - 32) × 5/9 + 273.15` |
| Kelvin → Celsius | `K - 273.15` |
| Kelvin → Fahrenheit | `(K - 273.15) × 9/5 + 32` |

---

## 🏗️ Core Components

### 1. TemperatureUnit Enum

Defines the supported temperature units and the Exit option.

```rust
enum TemperatureUnit {
    Celsius,
    Fahrenheit,
    Kelvin,
    Exit,
}
```

### 2. Temperature Struct

Stores the temperature value and its corresponding unit.

```rust
struct Tempreature {
    value: f32,
    unit: TemperatureUnit,
}
```

### 3. Conversion Methods

The `Tempreature` implementation contains three methods:

| Method | Description |
|---|---|
| `convert_to_celsius()` | Converts the current value to Celsius |
| `convert_to_fahrenheit()` | Converts the current value to Fahrenheit |
| `convert_to_kelvin()` | Converts the current value to Kelvin |

Each method uses `match` to identify the current unit and apply the appropriate formula.

### 4. Interactive Menus

The application uses `dialoguer::Select` to display interactive menus.

Two functions handle menu selection:

- `choose_temperature_unit()` – Selects the initial temperature unit.
- `choose_convert_tempreature()` – Selects the target conversion unit.

### 5. User Input

The `takes_input()` function reads a temperature from the terminal and parses it into an `f32` value.

---

## 🖥️ Example Output

```text
Choose temperature unit
> Celsius
  Fahrenheit
  Kelvin
  Exit

Please enter your temperature
25

Temperature {
    value: 25.0,
    unit: Celsius
}

Select unit to change with
  Celsius
> Fahrenheit
  Kelvin
  Exit

Converted Temperature is 77°F
```

---

## 📚 Rust Concepts Practiced

This project provides hands-on practice with:

- **Enums:** Representing temperature units.
- **Structs:** Storing related temperature data.
- **Methods and `impl`:** Defining conversion operations.
- **Pattern Matching:** Using `match` to select conversion formulas.
- **Mutable Variables:** Updating temperature values.
- **Functions:** Separating menus and input handling.
- **Loops:** Supporting repeated conversions.
- **Standard Input/Output:** Reading user input from the terminal.
- **External Crates:** Using `dialoguer` for interactive menus.

---

## 🔮 Future Improvements

- [ ] Implement absolute-zero validation.
- [ ] Improve invalid input handling.
- [ ] Implement the `Display` trait for cleaner output.
- [ ] Replace separate conversion methods with a reusable `convert_to()` method.
- [ ] Add unit tests for all six conversion cases.
- [ ] Add conversion history.

---

## 👨‍💻 Author

**Sahil Kumar**

GitHub: [@sahil-kumar-ai](https://github.com/sahil-kumar-ai)

---

*Built with Rust 🦀 as a hands-on project to practice programming fundamentals and explore Rust's type system.*