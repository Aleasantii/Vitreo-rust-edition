use slint::ComponentHandle;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = vitreo_ui::create_window()?;
    ui.run()?;
    Ok(())
}
