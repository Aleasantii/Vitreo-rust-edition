#[cfg(target_os = "android")]
use base64::Engine as _;
#[cfg(target_os = "android")]
use jni::{
    objects::{GlobalRef, JObject, JString},
    JavaVM,
};
#[cfg(target_os = "android")]
use serde::Deserialize;
#[cfg(target_os = "android")]
use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
#[cfg(target_os = "android")]
use std::{cell::RefCell, rc::Rc, sync::Arc};
#[cfg(target_os = "android")]
use vitreo_ui::LauncherApp;

#[cfg(target_os = "android")]
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AndroidAppRecord {
    label: String,
    package_name: String,
    activity_name: String,
    icon_base64: String,
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    if let Err(error) = run_android(app) {
        eprintln!("Vitreo startup failed: {error}");
    }
}

#[cfg(target_os = "android")]
fn run_android(app: slint::android::AndroidApp) -> Result<(), Box<dyn std::error::Error>> {
    slint::android::init(app.clone())?;
    let ui = vitreo_ui::create_window()?;

    // Convert Android's borrowed activity handle into a JNI GlobalRef once.
    // The global reference remains valid while Slint dispatches callbacks.
    let vm = Arc::new(unsafe { JavaVM::from_raw(app.vm_as_ptr().cast())? });
    let activity = create_activity_global_ref(&vm, &app)?;
    let records = discover_apps(&vm, &activity)?;
    let apps = records.into_iter().filter_map(to_slint_app).collect::<Vec<_>>();
    let saved_dock_ids = load_dock_ids(&vm, &activity).unwrap_or_default();
    let mut initial_dock = saved_dock_ids.iter()
        .filter_map(|id| apps.iter().find(|app| app.id.to_string() == *id).cloned())
        .take(4)
        .collect::<Vec<_>>();
    if initial_dock.is_empty() {
        initial_dock.extend(apps.iter().take(4).cloned());
    }

    let dock = Rc::new(RefCell::new(initial_dock));
    let all_apps = Rc::new(apps);
    let initial_dock_ids = dock.borrow().iter().map(|item| item.id.to_string()).collect::<Vec<_>>();
    let initial_home = all_apps.iter()
        .filter(|item| !initial_dock_ids.iter().any(|id| id == &item.id.to_string()))
        .cloned()
        .collect::<Vec<_>>();
    ui.set_app_count(all_apps.len() as i32);
    ui.set_apps(ModelRc::new(VecModel::from(initial_home)));
    ui.set_dock_apps(ModelRc::new(VecModel::from(dock.borrow().clone())));

    let weak = ui.as_weak();
    let searchable_apps = all_apps.clone();
    let search_dock = dock.clone();
    ui.on_search_changed(move |query| {
        let needle = query.trim().to_lowercase();
        let docked = search_dock.borrow();
        let filtered = searchable_apps
            .iter()
            .filter(|item| !docked.iter().any(|entry| entry.id == item.id))
            .filter(|item| needle.is_empty()
                || item.label.to_lowercase().contains(&needle)
                || item.id.to_lowercase().contains(&needle))
            .cloned()
            .collect::<Vec<_>>();
        if let Some(window) = weak.upgrade() {
            window.set_app_count(filtered.len() as i32 + docked.len() as i32);
            window.set_apps(ModelRc::new(VecModel::from(filtered)));
        }
    });

    let weak = ui.as_weak();
    let dock_state = dock.clone();
    let catalog = all_apps.clone();
    let persist_vm = vm.clone();
    let persist_activity = activity.clone();
    ui.on_add_to_dock(move |app_id| {
        let Some(app) = catalog.iter().find(|item| item.id == app_id).cloned() else {
            return;
        };
        let mut docked = dock_state.borrow_mut();
        if docked.iter().any(|item| item.id == app.id) || docked.len() >= 4 {
            return;
        }
        docked.push(app);
        let dock_snapshot = docked.clone();
        drop(docked);
        let ids = dock_snapshot.iter().map(|item| item.id.to_string()).collect::<Vec<_>>();
        if let Err(error) = save_dock_ids(&persist_vm, &persist_activity, &ids) {
            eprintln!("Vitreo: could not persist dock layout: {error}");
        }
        if let Some(window) = weak.upgrade() {
            let query = window.get_search_text().trim().to_lowercase();
            let dock_ids = dock_snapshot.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
            let home = catalog.iter()
                .filter(|item| !dock_ids.iter().any(|id| id == &item.id))
                .filter(|item| query.is_empty()
                    || item.label.to_lowercase().contains(&query)
                    || item.id.to_lowercase().contains(&query))
                .cloned()
                .collect::<Vec<_>>();
            window.set_app_count(home.len() as i32 + dock_snapshot.len() as i32);
            window.set_apps(ModelRc::new(VecModel::from(home)));
            window.set_dock_apps(ModelRc::new(VecModel::from(dock_snapshot)));
        }
    });

    let weak = ui.as_weak();
    let dock_state = dock.clone();
    let catalog = all_apps.clone();
    let persist_vm = vm.clone();
    let persist_activity = activity.clone();
    ui.on_remove_from_dock(move |app_id| {
        let mut docked = dock_state.borrow_mut();
        docked.retain(|item| item.id != app_id);
        let dock_snapshot = docked.clone();
        drop(docked);
        let ids = dock_snapshot.iter().map(|item| item.id.to_string()).collect::<Vec<_>>();
        if let Err(error) = save_dock_ids(&persist_vm, &persist_activity, &ids) {
            eprintln!("Vitreo: could not persist dock layout: {error}");
        }
        if let Some(window) = weak.upgrade() {
            let query = window.get_search_text().trim().to_lowercase();
            let dock_ids = dock_snapshot.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
            let home = catalog.iter()
                .filter(|item| !dock_ids.iter().any(|id| id == &item.id))
                .filter(|item| query.is_empty()
                    || item.label.to_lowercase().contains(&query)
                    || item.id.to_lowercase().contains(&query))
                .cloned()
                .collect::<Vec<_>>();
            window.set_app_count(home.len() as i32 + dock_snapshot.len() as i32);
            window.set_apps(ModelRc::new(VecModel::from(home)));
            window.set_dock_apps(ModelRc::new(VecModel::from(dock_snapshot)));
        }
    });

    let android_app = app.clone();
    let callback_vm = vm.clone();
    let callback_activity = activity.clone();
    ui.on_app_activated(move |app_id| {
        let Some((package_name, activity_name)) = app_id.split_once('|') else {
            return;
        };
        let package_name = package_name.to_owned();
        let activity_name = activity_name.to_owned();
        let vm = callback_vm.clone();
        let activity = callback_activity.clone();

        android_app.run_on_java_main_thread(Box::new(move || {
            let Ok(mut env) = vm.attach_current_thread() else {
                eprintln!("Vitreo: could not attach to the Android Java VM");
                return;
            };
            let Ok(package) = env.new_string(package_name) else {
                eprintln!("Vitreo: could not allocate package name");
                return;
            };
            let Ok(component) = env.new_string(activity_name) else {
                eprintln!("Vitreo: could not allocate activity name");
                return;
            };
            match env.call_method(
                activity.as_obj(),
                "launchInstalledApp",
                "(Ljava/lang/String;Ljava/lang/String;)Z",
                &[(&package).into(), (&component).into()],
            ) {
                Ok(result) => match result.z() {
                    Ok(true) => {}
                    Ok(false) => eprintln!("Vitreo: Android refused to launch the selected app"),
                    Err(error) => eprintln!("Vitreo: invalid launch result: {error}"),
                },
                Err(error) => eprintln!("Vitreo: launch bridge failed: {error}"),
            }
        }));
    });

    ui.run()?;
    Ok(())
}


#[cfg(target_os = "android")]
fn load_dock_ids(
    vm: &JavaVM,
    activity: &GlobalRef,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut env = vm.attach_current_thread()?;
    let result = env.call_method(
        activity.as_obj(),
        "loadDockIdsJson",
        "()Ljava/lang/String;",
        &[],
    )?.l()?;
    let json = JString::from(result);
    let json = env.get_string(&json)?.to_string_lossy().into_owned();
    Ok(serde_json::from_str(&json)?)
}

#[cfg(target_os = "android")]
fn save_dock_ids(
    vm: &JavaVM,
    activity: &GlobalRef,
    ids: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string(ids)?;
    let mut env = vm.attach_current_thread()?;
    let value = env.new_string(json)?;
    let saved = env.call_method(
        activity.as_obj(),
        "saveDockIdsJson",
        "(Ljava/lang/String;)Z",
        &[(&value).into()],
    )?.z()?;
    if !saved {
        return Err("Android SharedPreferences commit failed".into());
    }
    Ok(())
}

#[cfg(target_os = "android")]
fn create_activity_global_ref(
    vm: &JavaVM,
    app: &slint::android::AndroidApp,
) -> Result<GlobalRef, Box<dyn std::error::Error>> {
    let mut env = vm.attach_current_thread()?;

    // AndroidApp owns this activity handle. JObject::from_raw would normally
    // delete it on drop, so prevent that and retain our own JNI global ref.
    let borrowed_activity =
        unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let global = env.new_global_ref(&borrowed_activity)?;
    std::mem::forget(borrowed_activity);
    Ok(global)
}

#[cfg(target_os = "android")]
fn discover_apps(
    vm: &JavaVM,
    activity: &GlobalRef,
) -> Result<Vec<AndroidAppRecord>, Box<dyn std::error::Error>> {
    let mut env = vm.attach_current_thread()?;
    let result = env
        .call_method(
            activity.as_obj(),
            "discoverInstalledAppsJson",
            "()Ljava/lang/String;",
            &[],
        )?
        .l()?;
    let json = JString::from(result);
    let json = env.get_string(&json)?.to_string_lossy().into_owned();
    Ok(serde_json::from_str(&json)?)
}

#[cfg(target_os = "android")]
fn to_slint_app(record: AndroidAppRecord) -> Option<LauncherApp> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(record.icon_base64.as_bytes())
        .ok()?;
    let rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (width, height) = rgba.dimensions();
    let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(rgba.as_raw(), width, height);
    Some(LauncherApp {
        id: format!("{}|{}", record.package_name, record.activity_name).into(),
        label: record.label.into(),
        icon: Image::from_rgba8(pixels),
    })
}
