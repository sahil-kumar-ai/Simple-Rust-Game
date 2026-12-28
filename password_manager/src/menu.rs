use crate::credentials::Credential_Type;
use console::style;
use dialoguer::{Input, Select, theme::ColorfulTheme};

pub enum MenuOption {
    AddCredential,
    ViewCredentials,
    SearchCredential,
    UpdateCredential,
    DeleteCredential,
    GeneratePassword,
    Exit,
}

pub fn show_menu() -> MenuOption {
    let options = vec![
        "[+] Add Credential",
        "[=] View All Credentials",
        "[?] Search Credential",
        "[~] Update Credential",
        "[-] Delete Credential",
        "[*] Generate Password",
        "[x] Exit",
    ];

    println!();
    println!(
        "{}",
        style("  ╔══════════════════════════════════════════╗")
            .cyan()
            .bold()
    );
    println!(
        "{}",
        style("  ║                 VAULTX                   ║")
            .cyan()
            .bold()
    );
    println!(
        "{}",
        style("  ║          PERSONAL PASSWORD VAULT         ║")
            .cyan()
            .bold()
    );
    println!(
        "{}",
        style("  ╚══════════════════════════════════════════╝")
            .cyan()
            .bold()
    );
    println!();
    println!("  {}", style("Select an action to continue").white().bold());
    println!(
        "  {}",
        style("────────────────────────────────────────────").cyan()
    );

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select an operation")
        .items(&options)
        .default(0)
        .interact()
        .unwrap();

    println!();

    match selection {
        0 => MenuOption::AddCredential,
        1 => MenuOption::ViewCredentials,
        2 => MenuOption::SearchCredential,
        3 => MenuOption::UpdateCredential,
        4 => MenuOption::DeleteCredential,
        5 => MenuOption::GeneratePassword,
        6 => MenuOption::Exit,
        _ => unreachable!(),
    }
}

pub fn show_credential_type() -> Credential_Type {
    let options = vec![
        "[+] Instagram",
        "[=] Google",
        "[?] Bank_Account",
        "[~] UPI_PIN",
        "[-] Other",
        "[.] Exit",
    ];

    println!();
    println!(
        "{}",
        style("  ╔══════════════════════════════════════════╗")
            .cyan()
            .bold()
    );
    println!(
        "{}",
        style("  ║           CREDENTIAL SELECTION           ║")
            .cyan()
            .bold()
    );
    println!(
        "{}",
        style("  ╚══════════════════════════════════════════╝")
            .cyan()
            .bold()
    );
    println!();

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select an operation")
        .items(&options)
        .default(0)
        .interact()
        .unwrap();

    match selection {
        0 => Credential_Type::Instagram,
        1 => Credential_Type::Google,
        2 => Credential_Type::Bank_Account,
        3 => Credential_Type::UPI_PIN,
        4 => {
            let custom_type: String = Input::new()
                .with_prompt("Enter your credential type")
                .interact_text()
                .unwrap();

            Credential_Type::Other(custom_type)
        }
        5 => Credential_Type::exit,
        _ => unreachable!(),
    }
}
