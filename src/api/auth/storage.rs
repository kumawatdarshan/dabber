use crate::api::auth::errors::SessionStoreError;
use cookie_store::CookieStore;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::PathBuf;

pub struct FileSessionStore {
    path: PathBuf,
}

impl FileSessionStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<Option<CookieStore>, SessionStoreError> {
        if !self.path.exists() {
            return Ok(None);
        }
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        let store: CookieStore = serde_json::from_reader(reader)?;
        Ok(Some(store))
    }

    pub fn save(&self, store: &CookieStore) -> Result<(), SessionStoreError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = File::create(&self.path)?;
        let writer = BufWriter::new(file);
        serde_json::to_writer(writer, store)?;
        Ok(())
    }
}
