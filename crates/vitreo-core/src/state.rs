use serde::{Deserialize, Serialize};
use crate::{app::{AppId, AppInfo}, folder::AppFolder, layout::HomeLayout, theme::ThemeSettings};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LauncherState {
    pub layout: HomeLayout,
    pub folders: Vec<AppFolder>,
    pub theme: ThemeSettings,
    pub catalog: Vec<AppInfo>,
}
impl Default for LauncherState {
    fn default() -> Self {
        Self { layout: HomeLayout::default(), folders: Vec::new(), theme: ThemeSettings::default(), catalog: Vec::new() }
    }
}
impl LauncherState {
    pub fn search(&self, query: &str) -> Vec<&AppInfo> {
        let q = query.trim().to_lowercase();
        if q.is_empty() { return Vec::new(); }
        self.catalog.iter().filter(|a| a.label.to_lowercase().contains(&q) || a.package_name.to_lowercase().contains(&q)).collect()
    }
    pub fn create_folder(&mut self, id: impl Into<String>, name: impl Into<String>) -> bool {
        let id = id.into();
        if id.trim().is_empty() || self.folders.iter().any(|f| f.id == id) { return false; }
        self.folders.push(AppFolder::new(id, name)); true
    }
    pub fn add_to_folder(&mut self, folder_id: &str, app_id: AppId) -> bool {
        if !self.catalog.iter().any(|a| a.id == app_id) { return false; }
        self.folders.iter_mut().find(|f| f.id == folder_id).map(|f| f.add(app_id)).unwrap_or(false)
    }
    pub fn remove_app(&mut self, id: &AppId) {
        self.catalog.retain(|a| &a.id != id);
        self.layout.home.retain(|a| &a.id != id);
        self.layout.dock.items.retain(|a| &a.id != id);
        for f in &mut self.folders { f.remove(id); }
    }
}
