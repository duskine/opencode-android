use crate::session::Session;
use crate::store::Store;
use anyhow::Result;

pub struct Sessions {
    store: Store,
}

impl Sessions {
    pub fn new(store: Store) -> Self { Self { store } }
    pub fn create(&self, id: &str, directory: &str) -> Result<Session> {
        let s = Session::new(id, directory);
        self.store.insert(&s)?;
        Ok(s)
    }
    pub fn list(&self) -> Result<Vec<Session>> { self.store.list() }
}