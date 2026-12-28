use crate::matching_type::make_credential_type_string;
use console::style;
use rand;
use std::{collections::HashMap, io};

#[derive(Debug)]
pub enum Credential_Type {
    Instagram,
    Google,
    Bank_Account,
    UPI_PIN,
    Other(String),
    exit,
}

#[derive(Debug)]
pub struct Credential {
    pub password: String,
    pub credential_type: Credential_Type,
}

impl Credential {
    pub fn adding_credentials(
        credential_type: Credential_Type,
        credential: &mut Vec<Credential>,
        credential_map: &mut HashMap<String, String>,
    ) {
        let cred_type: String = make_credential_type_string(&credential_type);

        /*
        match credential_map.get(&cred_type) {
            Some(_) => {
                println!("{}", style(format!("A credential with {cred_type} already exists -> try update credential")).red().bold().underlined());
                return;
            },
            None => {}
        };
        */

        if credential_map.contains_key(&cred_type) {
            println!(
                "{}",
                style(format!(
                    "A credential with {cred_type} already exists -> try update credential"
                ))
                .red()
                .bold()
                .underlined()
            );
            return;
        }

        let password: String = loop {
            let password: String = taking_input(&credential_type);

            if password.len() < 5 {
                println!(
                    "Password must be atleast {}",
                    style("5 Char long").red().bold().underlined()
                );
            } else {
                break password;
            }
        };

        credential_map.insert(cred_type, password.clone());

        let cred: Credential = Credential {
            password,
            credential_type,
        };

        credential.push(cred);
        println!("Credential Added {:#?}", credential.last().unwrap());
    }

    pub fn view_all_credentials(credential_map: &HashMap<String, String>) {
        println!("Here are your all credentials ->");

        for (key, val) in credential_map.iter() {
            println!("{key} -> {val}");
        }
    }

    pub fn search_credentials(
        cred_type: Credential_Type,
        credential_map: &HashMap<String, String>,
    ) {
        let key: String = make_credential_type_string(&cred_type);

        let fetched_credential = match credential_map.get(&key) {
            Some(credential) => credential,
            None => {
                println!("{}", style("Credential not found!").red());
                return;
            }
        };

        println!("The Password for {} is {}", key, fetched_credential);
    }

    pub fn update_credential(
        credential_type: Credential_Type,
        credential_map: &mut HashMap<String, String>,
    ) {
        let string_credential: String = make_credential_type_string(&credential_type);

        match credential_map.get(&string_credential) {
            Some(_val) => {}
            None => {
                println!(
                    "{}",
                    style("Credential Not Found: Please add an credential of this type").red()
                );
                return;
            }
        };

        let new_credential: String = taking_input(&credential_type);

        credential_map.insert(string_credential.clone(), new_credential.clone());

        println!("Updated Credential -> {string_credential} : {new_credential}");
    }

    pub fn delete_credential(
        credential_type: &Credential_Type,
        credential_map: &mut HashMap<String, String>,
    ) {
        let string_credential: String = make_credential_type_string(credential_type);

        match credential_map.remove(&string_credential) {
            Some(_) => println!("{}", style("Credential deleted successfully!").green()),
            None => println!("{}", style("Credential deletion unsuccessful!").red()),
        };
    }

    pub fn generate_random_password(
        credential_map: &mut HashMap<String, String>,
        credential_type: &Credential_Type,
    ) {
        let cred_type: String = make_credential_type_string(&credential_type);

        if credential_map.contains_key(&cred_type) {
            println!(
                "{}",
                style(format!(
                    "A credential with {cred_type} already exists -> try update credential"
                ))
                .red()
                .bold()
                .underlined()
            );
            return;
        }

        let password_size: u8 = rand::random_range(12..=25);

        let lowercase: String = "abcdefghijklmnopqrstuvwxyz".to_string();
        let uppercase: String = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string();
        let digits: String = "0123456789".to_string();
        let special: String = "!@#$%^&*()_+-=[]{};:',.<>?/|~".to_string();

        let chars_pool: String = format!("{}{}{}{}", lowercase, uppercase, digits, special);

        let mut password: String = String::new();

        for _ in 0..=password_size {
            let pool_index: usize = rand::random_range(0..chars_pool.len());
            let random_char: char = chars_pool.chars().nth(pool_index).unwrap();

            password.push(random_char);
        }

        println!("Generated password for {cred_type} is {password}");

        credential_map.insert(cred_type, password);
    }
}

fn taking_input(credential_type: &Credential_Type) -> String {
    let cred_type: String = make_credential_type_string(credential_type);
    println!("Enter a passowrd for {:#?}:", cred_type);

    let mut input: String = String::new();
    io::stdin().read_line(&mut input).expect("Error");

    let input: String = input.trim().parse().unwrap();

    input
}
