pub mod app;
pub mod folder;
pub mod layout;
pub mod state;
pub mod theme;

#[cfg(test)]
mod tests {
    use crate::{app::{AppId, AppInfo}, layout::{Dock, HomeLayout, LayoutError, LayoutOp}, state::LauncherState};

    fn app(id: &str, label: &str) -> AppInfo {
        AppInfo { id: AppId(id.into()), label: label.into(), package_name: format!("dev.test.{id}"), activity_name: format!("{id}.Main") }
    }

    #[test]
    fn catalog_replacement_filters_invalid_entries_deduplicates_and_sorts() {
        let mut state = LauncherState::default();
        let duplicate = AppInfo {
            id: AppId("camera-alt".into()),
            label: "Cámara secundaria".into(),
            package_name: "dev.test.camera".into(),
            activity_name: "camera.Secondary".into(),
        };
        let invalid = AppInfo {
            id: AppId("invalid".into()),
            label: "   ".into(),
            package_name: "dev.test.invalid".into(),
            activity_name: "invalid.Main".into(),
        };
        state.replace_catalog(vec![app("z", "Zeta"), duplicate, app("camera", "Cámara"), invalid, app("a", "Agenda")]);
        assert_eq!(state.catalog.len(), 3);
        assert_eq!(state.catalog[0].label, "Agenda");
        assert_eq!(state.catalog[1].label, "Cámara");
        assert_eq!(state.catalog[2].label, "Zeta");
        assert!(state.app_by_id(&AppId("camera".into())).is_some());
        assert!(state.app_by_id(&AppId("camera-alt".into())).is_none());
    }

    #[test]
    fn dock_has_four_slots_and_does_not_evict() {
        let mut layout = HomeLayout::default();
        for id in ["a", "b", "c", "d"] { layout.apply(LayoutOp::AddToDock(app(id, id))).unwrap(); }
        assert_eq!(layout.dock.items.len(), Dock::CAPACITY);
        assert_eq!(layout.apply(LayoutOp::AddToDock(app("e", "e"))), Err(LayoutError::DockFull));
        assert_eq!(layout.dock.items[0].id, AppId("a".into()));
    }

    #[test]
    fn moving_between_home_and_dock_does_not_duplicate() {
        let mut layout = HomeLayout::default();
        layout.apply(LayoutOp::AddToHome(app("camera", "Camera"))).unwrap();
        layout.apply(LayoutOp::AddToDock(app("camera", "Camera"))).unwrap();
        assert!(layout.home.is_empty());
        assert_eq!(layout.dock.items.len(), 1);
        layout.apply(LayoutOp::AddToHome(app("camera", "Camera"))).unwrap();
        assert!(layout.dock.items.is_empty());
        assert_eq!(layout.home.len(), 1);
    }

    #[test]
    fn layout_reordering_and_removal_preserve_invariants() {
        let mut layout = HomeLayout::default();
        for id in ["a", "b", "c"] {
            layout.apply(LayoutOp::AddToHome(app(id, id))).unwrap();
        }
        layout.apply(LayoutOp::MoveHomeItem { from: 0, to: 2 }).unwrap();
        assert_eq!(
            layout.home.iter().map(|item| item.id.0.as_str()).collect::<Vec<_>>(),
            vec!["b", "c", "a"]
        );
        layout.apply(LayoutOp::MoveHomeItem { from: 9, to: 0 }).unwrap_err();
        layout.apply(LayoutOp::AddToDock(app("b", "b"))).unwrap();
        assert!(layout.home.iter().all(|item| item.id != AppId("b".into())));
        assert!(layout.is_valid());
        layout.apply(LayoutOp::Remove(AppId("b".into()))).unwrap();
        assert!(layout.dock.items.is_empty());
        assert!(layout.is_valid());
    }

    #[test]
    fn search_and_folder_rules_work() {
        let mut state = LauncherState::default();
        state.catalog.push(app("camera", "Cámara"));
        state.layout.apply(LayoutOp::AddToHome(app("camera", "Cámara"))).unwrap();
        assert_eq!(state.search("CÁM").len(), 1);
        assert!(state.create_folder("media", "Multimedia"));
        assert!(!state.create_folder("empty-name", "  "));
        assert!(state.add_to_folder("media", AppId("camera".into())));
        assert!(state.layout.home.is_empty());
        assert!(!state.add_to_folder("media", AppId("camera".into())));
        assert!(state.rename_folder("media", "Fotos"));
        assert!(!state.rename_folder("media", " "));
        assert!(state.create_folder("other", "Otros"));
        assert!(state.add_to_folder("other", AppId("camera".into())));
        assert!(state.folders[0].apps.is_empty());
        assert_eq!(state.folders[1].apps, vec![AppId("camera".into())]);
        assert!(state.remove_folder("other"));
        assert_eq!(state.folders.len(), 1);
        assert!(state.folders[0].apps.is_empty());
        assert_eq!(state.layout.home.len(), 1);
        assert_eq!(state.layout.home[0].id, AppId("camera".into()));
        state.remove_app(&AppId("camera".into()));
        assert!(state.catalog.is_empty());
        assert!(state.folders[0].apps.is_empty());
    }
}
