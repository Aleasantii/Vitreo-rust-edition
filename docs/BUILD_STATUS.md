# Build status

## Implementado

- Workspace Rust con crates separados para core, contratos de plataforma, UI Slint y entrada Android.
- Modelos de aplicaciones, Home, Dock de cuatro posiciones, carpetas y temas.
- Tests unitarios del core para catálogo, Dock, movimiento, búsqueda y carpetas.
- Actividad Android HOME basada en `NativeActivity`.
- Consulta de actividades launcher sin `QUERY_ALL_PACKAGES`.
- Carga de iconos PNG y aislamiento de errores por icono.
- Puente JNI Rust/Kotlin para consultar el catálogo y lanzar aplicaciones.
- Referencia JNI global retenida para las llamadas diferidas desde la UI.
- Lista Slint con búsqueda en memoria y apertura de aplicaciones.
- Workflow CI para generar un APK debug ARM64.

## Verificación

El último workflow debe finalizar correctamente antes de considerar que existe un APK descargable. La compilación de host de Slint y los tests del core habían pasado en un intento anterior; la compilación Android falló porque Slint no encontró `android.jar`. El workflow ahora exporta explícitamente `ANDROID_JAR`, `ANDROID_NDK_ROOT` y `ANDROID_NDK_HOME` y comprueba sus rutas antes de compilar.

Incluso con CI verde, falta instalar y probar el APK en un dispositivo físico. El APK debug no es una release firmada.

## Pendiente

- Home editable con cuadrícula, Dock y gestos.
- Persistencia y restauración del diseño.
- Carpetas y favoritos conectados a la UI.
- Refresco del catálogo en eventos de ciclo de vida y cambios de paquetes.
- Ajustes y temas funcionales.
- Pruebas de rendimiento, accesibilidad y consumo en tablet.
- Firma de release.
