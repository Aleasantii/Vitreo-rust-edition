package dev.vitreo.launcher

import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.drawable.Drawable
import android.os.Build
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.text.Collator
import java.util.Locale

/** One launchable activity exposed by Android's launcher-intent contract. */
data class InstalledLauncherApp(
    val label: String,
    val packageName: String,
    val activityName: String,
)

/** Lightweight package discovery; no QUERY_ALL_PACKAGES permission is required. */
object AndroidAppCatalog {
    fun discover(activity: VitreoActivity): List<InstalledLauncherApp> {
        val query = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        val resolved = if (Build.VERSION.SDK_INT >= 33) {
            activity.packageManager.queryIntentActivities(query, PackageManager.ResolveInfoFlags.of(0L))
        } else {
            @Suppress("DEPRECATION")
            activity.packageManager.queryIntentActivities(query, 0)
        }

        val byComponent = LinkedHashMap<String, InstalledLauncherApp>()
        for (item in resolved) {
            val info = item.activityInfo ?: continue
            val label = item.loadLabel(activity.packageManager)?.toString()?.trim().orEmpty()
            if (label.isEmpty()) continue
            val app = InstalledLauncherApp(label, info.packageName, info.name)
            byComponent["${info.packageName}/${info.name}"] = app
        }

        val collator = Collator.getInstance(Locale.getDefault())
        return byComponent.values.sortedWith { a, b ->
            collator.compare(a.label, b.label).takeIf { it != 0 }
                ?: a.packageName.compareTo(b.packageName)
        }
    }

    /** JSON bridge consumed by Rust through JNI. Includes the real Android launcher icon. */
    fun discoverAsJson(activity: VitreoActivity): String {
        val result = JSONArray()
        val pm = activity.packageManager
        discover(activity).forEach { app ->
            // A package can be removed or updated between discovery and icon loading.
            // One stale icon must not abort the entire launcher catalog.
            val icon = runCatching {
                pm.getActivityIcon(android.content.ComponentName(app.packageName, app.activityName))
            }.getOrNull() ?: return@forEach

            val encodedIcon = runCatching { drawableAsBase64(icon) }.getOrNull()
                ?: return@forEach

            val item = JSONObject()
                .put("label", app.label)
                .put("packageName", app.packageName)
                .put("activityName", app.activityName)
                .put("iconBase64", encodedIcon)
            result.put(item)
        }
        return result.toString()
    }

    private fun drawableAsBase64(drawable: Drawable): String {
        val size = 96
        val bitmap = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        drawable.setBounds(0, 0, size, size)
        drawable.draw(canvas)
        val output = ByteArrayOutputStream()
        bitmap.compress(Bitmap.CompressFormat.PNG, 100, output)
        bitmap.recycle()
        return Base64.encodeToString(output.toByteArray(), Base64.NO_WRAP)
    }

    fun launch(activity: VitreoActivity, packageName: String, activityName: String): Boolean {
        return try {
            val intent = Intent(Intent.ACTION_MAIN)
                .addCategory(Intent.CATEGORY_LAUNCHER)
                .setClassName(packageName, activityName)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            activity.startActivity(intent)
            true
        } catch (_: ActivityNotFoundException) {
            false
        } catch (_: SecurityException) {
            false
        }
    }
}
