# Android app discovery

Vitreo uses Android's launcher-intent contract rather than requesting broad package visibility.

- The manifest declares a `<queries>` entry for `ACTION_MAIN + CATEGORY_LAUNCHER`.
- `AndroidAppCatalog.discover()` returns launcher activities visible to the app, with label, package and activity names.
- Results are de-duplicated by component and sorted with the device locale.
- `AndroidAppCatalog.launch()` opens an explicit launcher component and returns a result instead of crashing the launcher when an app disappears.

This is the Android-side discovery/launch adapter. The current Slint screen is still a preview and does not yet consume this catalog. The next integration step is a JNI/event-loop bridge that feeds these records into Slint's model and routes icon taps back to `launch()`.

No `QUERY_ALL_PACKAGES` permission is used. Android package visibility therefore remains limited to launcher activities and other packages visible under the platform's normal rules.
