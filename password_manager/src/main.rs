mod credentials;
mod matching_type;
mod menu;

use credentials::{Credential, Credential_Type};
use menu::{MenuOption, show_credential_type, show_menu};
use std::collections::HashMap;

fn main() {
    let mut credential: Vec<Credential> = Vec::new();
    let mut credentials_map: HashMap<String, String> = HashMap::new();

    loop {
        let choice = show_menu();

        match choice {
            MenuOption::AddCredential => {
                let selected_credentials_type: Credential_Type = show_credential_type();

                match &selected_credentials_type {
                    Credential_Type::exit => continue,
                    _default => {}
                }

                Credential::adding_credentials(
                    selected_credentials_type,
                    &mut credential,
                    &mut credentials_map,
                );
            }
            MenuOption::ViewCredentials => Credential::view_all_credentials(&credentials_map),
            MenuOption::SearchCredential => {
                println!("Select a Credential Type to get password ->");
                let selected_credentials_type: Credential_Type = show_credential_type();

                match &selected_credentials_type {
                    Credential_Type::exit => continue,
                    _default => {}
                }

                Credential::search_credentials(selected_credentials_type, &credentials_map);
            }
            MenuOption::UpdateCredential => {
                let update_credential_type: Credential_Type = show_credential_type();

                match &update_credential_type {
                    Credential_Type::exit => continue,
                    _default => {}
                }

                Credential::update_credential(update_credential_type, &mut credentials_map);
            }
            MenuOption::DeleteCredential => {
                let selected_credentials_type: Credential_Type = show_credential_type();

                match &selected_credentials_type {
                    Credential_Type::exit => continue,
                    _default => {}
                }

                Credential::delete_credential(&selected_credentials_type, &mut credentials_map);
            }
            MenuOption::GeneratePassword => {
                let selected_credentials_type: Credential_Type = show_credential_type();

                match &selected_credentials_type {
                    Credential_Type::exit => continue,
                    _default => {}
                }

                Credential::generate_random_password(&mut credentials_map, &selected_credentials_type);
            },
            MenuOption::Exit => break,
        }
    }
}
