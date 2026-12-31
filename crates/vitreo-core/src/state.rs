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
        let name = name.into();
        if id.trim().is_empty() || name.trim().is_empty()
            || self.folders.iter().any(|f| f.id == id)
        {
            return false;
        }
        self.folders.push(AppFolder::new(id, name));
        true
    }

    /// Move an installed app into exactly one folder, removing it from Home,
    /// Dock, and any previous folder membership.
    pub fn add_to_folder(&mut self, folder_id: &str, app_id: AppId) -> bool {
        if !self.catalog.iter().any(|app| app.id == app_id) {
            return false;
        }
        let Some(target_index) = self.folders.iter().position(|folder| folder.id == folder_id) else {
            return false;
        };
        if self.folders[target_index].apps.contains(&app_id) {
            return false;
        }

        for folder in &mut self.folders {
            folder.remove(&app_id);
        }
        self.layout.home.retain(|app| app.id != app_id);
        self.layout.dock.items.retain(|app| app.id != app_id);

        self.folders
            .iter_mut()
            .find(|folder| folder.id == folder_id)
            .is_some_and(|folder| folder.add(app_id))
    }

    pub fn rename_folder(&mut self, folder_id: &str, new_name: impl Into<String>) -> bool {
        let new_name = new_name.into();
        if new_name.trim().is_empty() {
            return false;
        }
        let Some(folder) = self.folders.iter_mut().find(|folder| folder.id == folder_id) else {
            return false;
        };
        folder.name = new_name;
        true
    }

    /// Delete a folder and return its still-installed apps to the Home screen.
    pub fn remove_folder(&mut self, folder_id: &str) -> bool {
        let Some(index) = self.folders.iter().position(|folder| folder.id == folder_id) else {
            return false;
        };
        let folder = self.folders.remove(index);
        for app_id in folder.apps {
            if self.layout.dock.items.iter().any(|app| app.id == app_id)
                || self.layout.home.iter().any(|app| app.id == app_id)
            {
                continue;
            }
            if let Some(app) = self.catalog.iter().find(|app| app.id == app_id).cloned() {
                self.layout.home.push(app);
            }
        }
        true
    }
    pub fn remove_app(&mut self, id: &AppId) {
        self.catalog.retain(|a| &a.id != id);
        self.layout.home.retain(|a| &a.id != id);
        self.layout.dock.items.retain(|a| &a.id != id);
        for f in &mut self.folders { f.remove(id); }
    }
}
