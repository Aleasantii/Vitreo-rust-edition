# Vitreo Rust Edition

Launcher Android experimental construido con Rust y Slint. Proyecto independiente; no reutiliza código ni recursos gráficos del launcher original.

## Estado real

La base Android ya incluye descubrimiento de actividades lanzables, lectura de iconos, búsqueda en memoria y apertura de aplicaciones desde Slint mediante JNI. El flujo de compilación genera un APK debug para ARM64 cuando GitHub Actions termina correctamente.

**No es todavía un launcher completo ni una release validada en dispositivo.** La pantalla actual es una vista de aplicaciones; Home editable, Dock, carpetas, persistencia, ajustes y pruebas físicas siguen pendientes.

## Arquitectura

- `vitreo-core`: modelos y reglas de aplicaciones, Home, Dock, carpetas y temas.
- `vitreo-ui`: interfaz Slint y preview de escritorio.
- `vitreo-platform`: contratos para servicios específicos de plataforma.
- `vitreo-android`: entrada nativa, integración JNI y adaptación del catálogo a Slint.
- `platform/android`: empaquetado Gradle, manifiesto y puente Kotlin.

## Compilación y verificación

Desktop:

```sh
cargo test --workspace
cargo run -p vitreo-ui
```

Android requiere Rust stable, el target `aarch64-linux-android`, Android SDK Platform 36, NDK r30, JDK 17 y `cargo-ndk`. El workflow de GitHub Actions construye la biblioteca nativa, ejecuta Gradle y publica el APK debug como artefacto temporal.

Una compilación CI correcta demuestra que el paquete se ha generado; no sustituye la instalación y prueba en una tablet real. El APK debug no está firmado para distribución de producción.

## Trabajo pendiente

1. Pantalla Home con cuadrícula, Dock editable y gestos.
2. Persistencia local y restauración del diseño.
3. Carpetas y favoritos conectados a la interfaz.
4. Refresco del catálogo al volver a primer plano y tras instalar/desinstalar apps.
5. Ajustes y temas funcionales.
6. Accesibilidad, consumo de memoria/batería y pruebas en dispositivos reales.
7. Firma de release y distribución.

Android conserva bajo control del sistema Recents, autenticación segura, gestos y superficies privilegiadas.
