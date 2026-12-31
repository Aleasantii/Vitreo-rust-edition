# Vitreo Rust Edition — roadmap

## Base implementada

- Workspace Rust separado en core, contratos de plataforma, UI Slint y entrada Android.
- Modelos del core para catálogo, Home, Dock de cuatro posiciones, carpetas y preferencias de tema.
- Tests unitarios del core.
- Actividad Android HOME y descubrimiento de actividades launcher.
- Iconos Android exportados como PNG.
- Puente JNI para alimentar Slint y abrir aplicaciones.
- Búsqueda en memoria y workflow de APK debug ARM64.

## Próximas fases

1. **Home funcional:** cuadrícula adaptable, páginas, Dock persistente y edición por gestos.
2. **Persistencia:** guardar/restaurar layout, carpetas, favoritos y tema.
3. **Ciclo de vida:** refrescar catálogo al reanudar y reaccionar a paquetes instalados/desinstalados.
4. **Personalización:** ajustes, temas, fondos y tamaños de iconos.
5. **Calidad:** pruebas de accesibilidad, memoria, batería, orientación y tablet real.
6. **Distribución:** APK release firmado y procedimiento de actualización.

## Criterio de aceptación

Una función solo se considera terminada cuando está implementada, cubierta por pruebas cuando sea posible y validada en un dispositivo Android real. Un workflow CI correcto valida la compilación, no la experiencia completa en hardware.
