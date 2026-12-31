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
    /// Replace the installed-app snapshot with a deterministic, de-duplicated catalog.
    /// Android package discovery is responsible for supplying launcher activities.
    pub fn replace_catalog(&mut self, apps: impl IntoIterator<Item = AppInfo>) {
        let mut catalog: Vec<AppInfo> = Vec::new();
        for app in apps {
            if app.id.0.trim().is_empty()
                || app.label.trim().is_empty()
                || app.package_name.trim().is_empty()
                || app.activity_name.trim().is_empty()
            {
                continue;
            }
            if let Some(existing) = catalog.iter_mut().find(|item| item.package_name == app.package_name) {
                // Keep the lexicographically preferred launch target as one coherent record.
                // Replacing the whole record prevents its ID and activity from disagreeing.
                if app.label < existing.label {
                    *existing = app;
                }
            } else {
                catalog.push(app);
            }
        }
        catalog.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase())
            .then_with(|| a.package_name.cmp(&b.package_name)));
        self.catalog = catalog;
    }

    pub fn app_by_id(&self, id: &AppId) -> Option<&AppInfo> {
        self.catalog.iter().find(|app| &app.id == id)
    }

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
