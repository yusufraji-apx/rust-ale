use std::{error::Error, fs};

use openssl::symm::Cipher;

use crate::config::AppConfig;

#[derive(Debug, Clone)]
pub struct Crypt {
    dek: Vec<u8>,
    iv: Vec<u8>,
}

impl Crypt {
    pub fn new(config: &AppConfig) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let iv_hex = fs::read_to_string(config.iv_path.as_path())?;
        let iv = hex::decode(iv_hex.trim())?;

        let dek_hex = fs::read_to_string(config.dek_path.as_path())?;
        let dek = hex::decode(dek_hex.trim())?;

        Ok(Self { iv, dek })
    }
    pub fn encrypt(&self, data: &impl ToString) -> String {
        let encrypted = openssl::symm::encrypt(
            Cipher::aes_256_cbc(),
            &self.dek,
            Some(&self.iv),
            data.to_string().as_bytes(),
        )
        .unwrap();

        hex::encode(&encrypted)
    }

    pub fn decrypt(&self, data: &impl ToString) -> String {
        let decrypted = openssl::symm::decrypt(
            Cipher::aes_256_cbc(),
            &self.dek,
            Some(&self.iv),
            &hex::decode(data.to_string()).unwrap(),
        )
        .unwrap();

        String::from_utf8_lossy(&decrypted).to_string()
    }
}
