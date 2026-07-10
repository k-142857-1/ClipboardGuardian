pub mod bank_card;
pub mod credentials;
pub mod identity;
pub mod network;

use guardian_core::GuardianError;

pub fn matches_builtin(name: &str, text: &str) -> Result<bool, GuardianError> {
    match name {
        "bank_card_luhn" => Ok(bank_card::contains_luhn_card(text)),
        "jwt" => Ok(credentials::contains_jwt(text)),
        "pem_private_key" => Ok(credentials::contains_pem_private_key(text)),
        "api_key_prefix" => Ok(credentials::contains_api_key_prefix(text)),
        "database_url" => Ok(credentials::contains_database_url(text)),
        "ipv4" => Ok(network::contains_ipv4(text)),
        "email" => Ok(network::contains_email(text)),
        "regional_identity_placeholder" => Ok(identity::matches_regional_identity_placeholder(text)),
        other => Err(GuardianError::UnsupportedBuiltin {
            name: other.to_string(),
        }),
    }
}
