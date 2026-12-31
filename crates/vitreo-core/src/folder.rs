use serde::{Deserialize, Serialize};
use crate::app::{AppId, AppInfo};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AppFolder {
    pub id: String,
    pub name: String,
    pub apps: Vec<AppId>,
}
impl AppFolder {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), apps: Vec::new() }
    }
    pub fn add(&mut self, id: AppId) -> bool {
        if self.apps.contains(&id) { return false; }
        self.apps.push(id); true
    }
    pub fn remove(&mut self, id: &AppId) -> bool {
        let n = self.apps.len(); self.apps.retain(|x| x != id); n != self.apps.len()
    }
    pub fn resolve<'a>(&self, catalog: &'a [AppInfo]) -> Vec<&'a AppInfo> {
        self.apps.iter().filter_map(|id| catalog.iter().find(|app| &app.id == id)).collect()
    }
}
