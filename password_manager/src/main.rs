mod credentials;
mod menu;
mod matching_type;

use credentials::{Credential, Credential_Type};
use menu::{MenuOption, show_menu, show_credential_type};

fn main() {
    let mut credential: Vec<Credential> = Vec::new();

    loop {
        let choice = show_menu();

        match choice {
            MenuOption::AddCredential => {
                let selected_credentials_type: Credential_Type = show_credential_type();
                match &selected_credentials_type {
                    Credential_Type::exit => continue,
                    default => {}
                }
                Credential::adding_credentials(selected_credentials_type, &mut credential);

                println!("Added expense {:#?}", credential[credential.len() - 1]);
            },
            MenuOption::ViewCredentials => Credential::view_all_credentials(&credential),
            MenuOption::SearchCredential => println!("Searching PAssword"),
            MenuOption::UpdateCredential => println!("Updating PAssword"),
            MenuOption::DeleteCredential => println!("DEleting"),
            MenuOption::GeneratePassword => println!("Generting password"),
            MenuOption::Exit => break,
        }
    }
}
