package dev.vitreo.launcher

import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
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
            activity.packageManager.queryIntentActivities(
                query,
                PackageManager.ResolveInfoFlags.of(0L),
            )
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

    fun launch(activity: VitreoActivity, app: InstalledLauncherApp): Boolean {
        return try {
            val intent = Intent(Intent.ACTION_MAIN)
                .addCategory(Intent.CATEGORY_LAUNCHER)
                .setClassName(app.packageName, app.activityName)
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
