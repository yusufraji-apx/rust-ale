use std::path::PathBuf;

#[derive(Debug)]
pub struct AppConfig {
    pub dek_path: PathBuf,
    pub iv_path: PathBuf,
}
