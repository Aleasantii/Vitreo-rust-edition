# Build status

## Implemented in the repository

- Android HOME activity based on a `NativeActivity` subclass.
- Correct XML manifest and launcher-intent package visibility query.
- Kotlin PackageManager adapter for installed launcher activities.
- Real Android launcher icons exported as compact PNG data.
- JNI bridge from Rust to the current Android Activity.
- Slint app list populated from the Android catalog.
- Live text filtering against app labels and package/activity identifiers.
- Taps schedule app launches on Android's Java main thread.
- Documentation: `docs/ANDROID_APP_BRIDGE.md`.

## Verification

The GitHub Actions workflow is configured to run core tests, build the Rust Android shared library for `arm64-v8a`, package a debug APK and upload it as an artifact.

No workflow run or successful APK artifact has been returned for the latest commits yet. Therefore compilation and runtime behavior are **not verified**. Do not treat this repository state as an installable release until the workflow passes and the APK is tested on a physical Android device.

## Remaining product work

This increment closes the first installed-app interaction path. A full launcher still needs persistent home-screen layout, dock/favorites editing, folders, widgets, app drawer polish, lifecycle/resume refresh, settings and release signing.
