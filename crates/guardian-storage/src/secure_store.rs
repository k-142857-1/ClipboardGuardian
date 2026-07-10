use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecureStoreError {
    #[error("secure storage is not implemented in phase 1")]
    Unsupported,
}

pub trait SecureStore {
    fn store_config_secret(&self, _key: &str, _value: &[u8]) -> Result<(), SecureStoreError> {
        Err(SecureStoreError::Unsupported)
    }
}
