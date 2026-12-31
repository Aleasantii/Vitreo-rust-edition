# Android app catalog bridge

Vitreo uses Android's launcher-intent contract rather than requesting the broad `QUERY_ALL_PACKAGES` permission.

## Data flow

1. `VitreoActivity` remains a thin `NativeActivity` subclass.
2. Rust calls `discoverInstalledAppsJson()` through JNI on the current Activity.
3. Kotlin queries `ACTION_MAIN + CATEGORY_LAUNCHER`, reads each activity label and renders its launcher Drawable into a small PNG icon.
4. Kotlin returns a JSON snapshot containing label, package, activity and Base64 PNG.
5. Rust decodes each icon into a Slint RGBA image and publishes a `VecModel` to the window.
6. Slint search emits `search_changed`; Rust filters the in-memory snapshot, without re-querying PackageManager.
7. Tapping a row schedules `launchInstalledApp(package, activity)` on Android's Java main thread.

## Build and verification

The Android workflow builds the `vitreo-android` cdylib for `arm64-v8a`, packages it in the Gradle app, and uploads a debug APK artifact. A successful CI run is required before treating the APK as validated. The APK is not a Play Store release and is not signed with a production key.

## Scope

This bridge provides installed-app discovery, app labels, Android launcher icons, live text filtering and app launching. Home-screen arrangement, persistent favorites/Dock, folders, widgets, notification access and release signing remain separate implementation work.
