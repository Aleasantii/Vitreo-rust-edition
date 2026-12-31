# Vitreo Rust Edition

Launcher Android experimental construido con Rust y Slint. Proyecto independiente; no reutiliza código ni recursos gráficos del launcher original.

## Estado real
Este repositorio contiene una base de desarrollo y una preview visual. **Todavía no es un launcher terminado ni tiene una APK validada.** La detección y apertura de aplicaciones Android, persistencia, widgets y notificaciones están pendientes.

## Arquitectura
- `vitreo-core`: modelo de aplicaciones, Home, Dock, carpetas y temas.
- `vitreo-ui`: interfaz Slint.
- `vitreo-platform`: contratos para servicios Android.
- `vitreo-android`: punto de entrada nativo.
- `platform/android`: empaquetado Android y actividad NativeActivity.

## Compilación
Desktop: `cargo test --workspace` y `cargo run -p vitreo-ui`.

Android: requiere Rust stable, Android SDK/NDK, JDK 17 y cargo-ndk. El workflow de GitHub Actions intenta generar un APK debug arm64. El resultado de Actions es la única confirmación de compilación; una APK debug no es una release firmada.

## Prioridades
1. Catálogo real de aplicaciones Android y apertura de actividades.
2. Conectar Home, Dock, búsqueda y carpetas con la interfaz.
3. Persistencia local.
4. Widgets y superficies de notificaciones compatibles con las APIs Android.
5. Optimización y pruebas en dispositivos reales.

Android conserva Recents, autenticación segura, gestos y superficies privilegiadas del sistema.
