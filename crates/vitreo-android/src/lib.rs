#[cfg(target_os = "android")]
use base64::Engine as _;
#[cfg(target_os = "android")]
use jni::{objects::{JObject, JString}, JavaVM};
#[cfg(target_os = "android")]
use serde::Deserialize;
#[cfg(target_os = "android")]
use slint::{Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
#[cfg(target_os = "android")]
use std::rc::Rc;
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
    let records = discover_apps(&app)?;
    let apps = records.into_iter().filter_map(to_slint_app).collect::<Vec<_>>();
    ui.set_app_count(apps.len() as i32);
    ui.set_apps(ModelRc::new(VecModel::from(apps.clone())));

    let searchable = Rc::new(apps);
    let weak = ui.as_weak();
    let searchable_apps = searchable.clone();
    ui.on_search_changed(move |query| {
        let needle = query.trim().to_lowercase();
        let filtered = searchable_apps.iter().filter(|item| {
            item.label.to_lowercase().contains(&needle)
                || item.id.to_lowercase().contains(&needle)
        }).cloned().collect::<Vec<_>>();
        if let Some(window) = weak.upgrade() {
            window.set_app_count(filtered.len() as i32);
            window.set_apps(ModelRc::new(VecModel::from(filtered)));
        }
    });

    let android_app = app.clone();
    ui.on_app_activated(move |app_id| {
        let Some((package_name, activity_name)) = app_id.split_once('|') else { return };
        let package_name = package_name.to_owned();
        let activity_name = activity_name.to_owned();
        let vm_ptr = android_app.vm_as_ptr() as usize;
        let activity_ptr = android_app.activity_as_ptr() as usize;
        android_app.run_on_java_main_thread(Box::new(move || {
            let vm = unsafe { JavaVM::from_raw(vm_ptr as *mut jni::sys::JavaVM) };
            let Ok(vm) = vm else { return };
            let Ok(mut env) = vm.attach_current_thread() else { return };
            let activity = unsafe { JObject::from_raw(activity_ptr as jni::sys::jobject) };
            let Ok(package) = env.new_string(package_name) else { return };
            let Ok(component) = env.new_string(activity_name) else { return };
            let _ = env.call_method(
                &activity,
                "launchInstalledApp",
                "(Ljava/lang/String;Ljava/lang/String;)Z",
                &[(&package).into(), (&component).into()],
            );
        }));
    });

    ui.run()?;
    Ok(())
}

#[cfg(target_os = "android")]
fn discover_apps(app: &slint::android::AndroidApp) -> Result<Vec<AndroidAppRecord>, Box<dyn std::error::Error>> {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast())? };
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let result = env.call_method(&activity, "discoverInstalledAppsJson", "()Ljava/lang/String;", &[])?.l()?;
    let json = JString::from(result);
    let json = env.get_string(&json)?.to_string_lossy().into_owned();
    Ok(serde_json::from_str(&json)?)
}

#[cfg(target_os = "android")]
fn to_slint_app(record: AndroidAppRecord) -> Option<LauncherApp> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(record.icon_base64.as_bytes()).ok()?;
    let rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let (width, height) = rgba.dimensions();
    let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(rgba.as_raw(), width, height);
    Some(LauncherApp {
        id: format!("{}|{}", record.package_name, record.activity_name).into(),
        label: record.label.into(),
        icon: Image::from_rgba8(pixels),
    })
}
