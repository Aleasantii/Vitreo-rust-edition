package dev.vitreo.launcher

import android.app.NativeActivity

/** Thin Android framework entry point. Rust/Slint owns rendering. */
class VitreoActivity : NativeActivity() {
    /** Android-side adapter, ready for the Rust/Slint event-loop bridge. */
    fun discoverInstalledApps(): List<InstalledLauncherApp> =
        AndroidAppCatalog.discover(this)

    /** Opens a component returned by discoverInstalledApps(). */
    fun launchInstalledApp(app: InstalledLauncherApp): Boolean =
        AndroidAppCatalog.launch(this, app)
}
