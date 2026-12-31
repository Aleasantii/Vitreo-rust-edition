# Vitreo Rust Edition — roadmap

## Implemented foundation
- Rust workspace split into core, platform contracts, Slint UI and Android native entry.
- Core models for installed apps, Home, four-slot Dock, folders and theme preferences.
- Unit tests for Dock capacity, moving items and folder/search cleanup.
- GitHub Actions workflow for core tests and an arm64 Android debug build.

## Not yet implemented
- Android package/activity discovery and launcher intents.
- Live app icon loading and app list binding to Slint.
- Drag-and-drop, folder editing and persistent user layout.
- Android widget host, notification listener and system integrations.
- Signed release APK and real-device validation.

## Acceptance criteria
A feature is complete only after it is implemented, covered by tests where possible, and validated on a real Android device. The initial workflow output is a debug APK, not a production release.
