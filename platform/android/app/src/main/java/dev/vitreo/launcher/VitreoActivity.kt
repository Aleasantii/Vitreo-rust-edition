package dev.vitreo.launcher

import android.app.NativeActivity

/** Thin Android bridge. Rendering and launcher state remain in Rust/Slint. */
class VitreoActivity : NativeActivity() {
    /** Called by Rust/JNI to obtain the visible launcher applications and their icons. */
    fun discoverInstalledAppsJson(): String = AndroidAppCatalog.discoverAsJson(this)

    /** Called by Rust/JNI after the user taps an app tile. */
    fun launchInstalledApp(packageName: String, activityName: String): Boolean =
        AndroidAppCatalog.launch(this, packageName, activityName)
}
