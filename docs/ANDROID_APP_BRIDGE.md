# Android app catalog bridge

Vitreo usa el contrato de intents de Android en lugar de solicitar el permiso amplio `QUERY_ALL_PACKAGES`.

## Flujo de datos

1. `VitreoActivity` es una subclase ligera de `NativeActivity`.
2. Rust obtiene una referencia JNI global propia de la actividad Android.
3. Rust llama a `discoverInstalledAppsJson()` mediante JNI.
4. Kotlin consulta `ACTION_MAIN + CATEGORY_LAUNCHER`, obtiene las etiquetas y convierte los iconos del launcher a PNG.
5. Los errores al cargar iconos individuales se aíslan para que una app eliminada no interrumpa todo el catálogo.
6. Kotlin devuelve JSON con etiqueta, paquete, actividad e icono PNG en Base64.
7. Rust decodifica cada icono a una imagen RGBA de Slint y publica el modelo en la ventana.
8. La búsqueda Slint emite `search_changed`; Rust filtra la instantánea en memoria.
9. Al tocar una fila, Rust programa `launchInstalledApp(package, activity)` en el hilo principal de Java.

## Build y verificación

El workflow Android compila el `vitreo-android` cdylib para `arm64-v8a`, lo empaqueta con Gradle y sube un APK debug como artefacto. El backend Android de Slint necesita localizar `android.jar`; CI exporta explícitamente `ANDROID_JAR` junto con las rutas del NDK.

Se necesita una ejecución CI satisfactoria y una prueba en dispositivo físico antes de considerar validado el APK. No es una release de Play Store ni está firmado con una clave de producción.

## Alcance

El puente proporciona descubrimiento de aplicaciones, etiquetas, iconos, filtrado de texto y apertura de actividades. La cuadrícula Home, el Dock editable, carpetas, persistencia, widgets, notificaciones, refresco por ciclo de vida y firma de release son trabajo independiente pendiente.
