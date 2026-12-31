# Vitreo Rust Edition

Launcher Android experimental construido con Rust y Slint. Proyecto independiente, diseñado inicialmente para dispositivos ARM64.

## Estado actual

La aplicación Android ya contiene:
- Descubrimiento de actividades con categoría `MAIN/LAUNCHER` mediante PackageManager.
- Lectura y visualización de iconos reales de Android.
- Búsqueda local de aplicaciones.
- Apertura de aplicaciones mediante un puente JNI entre Slint/Rust y Kotlin.
- Cuadrícula de aplicaciones y Dock de hasta cuatro elementos.
- Añadir y quitar aplicaciones del Dock.
- Persistencia de los identificadores del Dock mediante SharedPreferences.

El núcleo Rust incluye modelos y reglas para catálogo, Home, Dock, carpetas y temas. Las reglas de carpetas se están reforzando con pruebas; todavía no están conectadas a controles de la interfaz.

**No se debe considerar una versión final hasta que el workflow Android termine en verde, se descargue e inspeccione el APK y se instale y pruebe en un dispositivo real.** La validación física en una Lenovo Tab M11 aún está pendiente.

## Arquitectura

- `vitreo-core`: modelos y reglas de aplicaciones, Home, Dock, carpetas y temas.
- `vitreo-ui`: interfaz Slint y preview de escritorio.
- `vitreo-platform`: contratos para servicios específicos de plataforma.
- `vitreo-android`: entrada nativa, integración JNI y adaptación del catálogo a Slint.
- `platform/android`: empaquetado Gradle, manifiesto y puente Kotlin.

## Compilación local

Desktop:

```sh
cargo test --workspace
cargo check -p vitreo-ui
cargo run -p vitreo-ui
```

Android requiere Rust stable, el target `aarch64-linux-android`, Android SDK Platform 36, NDK r30, JDK 17 y `cargo-ndk`. El workflow de GitHub Actions construye la biblioteca nativa, ejecuta Gradle y publica un APK debug como artefacto temporal cuando todas las comprobaciones pasan.

El APK debug no está firmado para distribución de producción. Una compilación CI correcta demuestra que el paquete se ha generado, pero no sustituye la instalación y prueba en una tablet real.

## Trabajo pendiente

1. Ejecutar y corregir las pruebas de workspace y compilación cruzada Android.
2. Conectar carpetas a la interfaz: crear, renombrar, abrir, mover apps y eliminar.
3. Permitir reordenar Home y Dock mediante controles accesibles.
4. Persistir y restaurar el diseño completo, no solo el Dock.
5. Actualizar el catálogo al volver a primer plano y después de instalar/desinstalar aplicaciones.
6. Añadir ajustes y temas funcionales.
7. Revisar accesibilidad, orientación, consumo de memoria/batería y comportamiento como HOME en hardware real.
8. Preparar firma de release y distribución.

Android conserva bajo control del sistema Recents, autenticación segura, gestos y superficies privilegiadas.
