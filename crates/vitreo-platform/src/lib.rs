use vitreo_core::app::AppInfo;
#[derive(Debug)]
pub enum PlatformError { PermissionDenied, Unsupported, PlatformFailure(String) }
pub trait AppCatalog { fn installed_apps(&self) -> Result<Vec<AppInfo>, PlatformError>; }
pub trait AppLauncher { fn launch(&self, package_name: &str, activity_name: &str) -> Result<(), PlatformError>; }
