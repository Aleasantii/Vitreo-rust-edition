package dev.vitreo.launcher

import android.app.NativeActivity

/** Thin Android bridge. Rendering and launcher state remain in Rust/Slint. */
class VitreoActivity : NativeActivity() {
    /** Called by Rust/JNI to obtain the visible launcher applications and their icons. */
    fun discoverInstalledAppsJson(): String = AndroidAppCatalog.discoverAsJson(this)

    /** Persistent launcher preferences stored in the app's private SharedPreferences. */
    fun loadDockIdsJson(): String =
        getSharedPreferences("vitreo_launcher", MODE_PRIVATE).getString("dock_ids", "[]") ?: "[]"

    fun saveDockIdsJson(json: String): Boolean =
        getSharedPreferences("vitreo_launcher", MODE_PRIVATE).edit().putString("dock_ids", json).commit()

    /** Called by Rust/JNI after the user taps an app tile. */
    fun launchInstalledApp(packageName: String, activityName: String): Boolean =
        AndroidAppCatalog.launch(this, packageName, activityName)
}
