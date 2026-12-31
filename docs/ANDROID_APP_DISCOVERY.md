# Android app discovery

Vitreo usa el contrato de intents del launcher de Android, sin solicitar el permiso amplio `QUERY_ALL_PACKAGES`.

- El manifiesto declara una consulta `ACTION_MAIN + CATEGORY_LAUNCHER`.
- `AndroidAppCatalog.discover()` obtiene las actividades lanzables visibles para la aplicación.
- Los resultados se ordenan con la configuración regional del dispositivo.
- La exportación JSON incluye etiqueta, paquete, actividad e icono PNG codificado en Base64.
- Los fallos de lectura de un icono individual se aíslan; una app desinstalada durante la consulta no debe cancelar todo el catálogo.
- Rust convierte los iconos en imágenes Slint, publica el modelo y filtra la lista en memoria.
- Al tocar una fila, Rust programa la llamada Kotlin en el hilo principal de Android.

## Límites actuales

El catálogo es una instantánea inicial. Todavía falta refrescarlo al reanudar la actividad o al cambiar los paquetes instalados. El catálogo del core aún no gobierna la pantalla Home, los favoritos ni el Dock.

No se solicita `QUERY_ALL_PACKAGES`. La visibilidad de paquetes queda limitada a las actividades launcher y a las reglas normales de Android.
