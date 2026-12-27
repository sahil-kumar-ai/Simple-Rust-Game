use std::io;
use crate::matching_type::make_credential_type_string;

#[derive(Debug)]
pub enum Credential_Type {
    Instagram,
    Google,
    Bank_Account,
    UPI_PIN,
    Other(String),
    exit
}

#[derive(Debug)]
pub struct Credential {
    pub password : String,
    pub credential_type : Credential_Type
}

impl Credential {
    pub fn adding_credentials(credential_type: Credential_Type, credential : &mut Vec<Credential>) {
        let password: String = taking_input(&credential_type);

        let expense: Credential = Credential{
            password,
            credential_type,
        };

        credential.push(expense);
    }

    pub fn view_all_credentials(credential: &Vec<Credential>) {
        println!("Here are your all credentials -> {:#?}", credential);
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