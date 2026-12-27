use crate::credentials::Credential_Type;

pub fn make_credential_type_string(credential_type: &Credential_Type) -> String {
    match credential_type {
        Credential_Type::Bank_Account => "Bank Account".to_string(),
        Credential_Type::Google => "Google".to_string(),
        Credential_Type::UPI_PIN => "UPI PIN".to_string(),
        Credential_Type::Instagram => "Instagram".to_string(),
        Credential_Type::Other(value) => value.clone(),
        Credential_Type::exit => unreachable!(),
    }
}
