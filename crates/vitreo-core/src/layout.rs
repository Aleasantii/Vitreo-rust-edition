use serde::{Deserialize, Serialize};
use thiserror::Error;
use crate::app::{AppId, AppInfo};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dock { pub items: Vec<AppInfo> }
impl Dock { pub const CAPACITY: usize = 4; }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HomeLayout { pub home: Vec<AppInfo>, pub dock: Dock }

#[derive(Clone, Debug)]
pub enum LayoutOp {
    AddToHome(AppInfo), AddToDock(AppInfo), Remove(AppId),
    MoveHomeItem { from: usize, to: usize }, MoveDockItem { from: usize, to: usize },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LayoutError {
    #[error("home index is invalid")] InvalidHomeIndex,
    #[error("dock index is invalid")] InvalidDockIndex,
    #[error("dock is full")] DockFull,
}
impl HomeLayout {
    pub fn apply(&mut self, op: LayoutOp) -> Result<(), LayoutError> {
        match op {
            LayoutOp::AddToHome(app) => {
                self.dock.items.retain(|item| item.id != app.id);
                if !self.home.iter().any(|item| item.id == app.id) {
                    self.home.push(app);
                }
            }
            LayoutOp::AddToDock(app) => {
                if self.dock.items.iter().any(|item| item.id == app.id) {
                    self.home.retain(|item| item.id != app.id);
                    return Ok(());
                }
                if self.dock.items.len() >= Dock::CAPACITY {
                    return Err(LayoutError::DockFull);
                }
                self.home.retain(|item| item.id != app.id);
                self.dock.items.push(app);
            }
            LayoutOp::Remove(id) => {
                self.home.retain(|a| a.id != id); self.dock.items.retain(|a| a.id != id);
            }
            LayoutOp::MoveHomeItem { from, to } => {
                if from >= self.home.len() || to >= self.home.len() { return Err(LayoutError::InvalidHomeIndex); }
                let item = self.home.remove(from); self.home.insert(to, item);
            }
            LayoutOp::MoveDockItem { from, to } => {
                if from >= self.dock.items.len() || to >= self.dock.items.len() { return Err(LayoutError::InvalidDockIndex); }
                let item = self.dock.items.remove(from); self.dock.items.insert(to, item);
            }
        }
        debug_assert!(self.is_valid()); Ok(())
    }
    pub fn is_valid(&self) -> bool {
        if self.dock.items.len() > Dock::CAPACITY { return false; }
        let mut ids = std::collections::HashSet::new();
        self.home.iter().chain(self.dock.items.iter()).all(|app| ids.insert(&app.id))
    }
}
