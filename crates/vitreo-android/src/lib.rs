#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    if let Err(error) = run_android(app) { eprintln!("Vitreo startup failed: {error}"); }
}
#[cfg(target_os = "android")]
fn run_android(app: slint::android::AndroidApp) -> Result<(), Box<dyn std::error::Error>> {
    slint::android::init(app)?;
    let ui = vitreo_ui::create_window()?;
    ui.run()?;
    Ok(())
}
