# 6. Instalador, actualizaciones y una sola conexión

Estado: aceptada.

## Decisión

- El `.exe` lleva adentro el runtime de C (`+crt-static`): abre en una PC sin el «Visual C++ Redistributable». `cargo xtask check` lee la tabla de imports y falla si aparece `VCRUNTIME140.dll`.
- Velopack (MIT) arma un `Setup.exe` que instala sin permisos de administrador, con acceso directo y desinstalador, y un `.zip` portable. Lo hace `release.yml` al subir un tag `vX.Y.Z`, con los SHA-256, y publica la Release con las notas del CHANGELOG (antes quedaba como borrador; desde diciembre de 2026 se publica sola para que subir el tag alcance para actualizar a todos).
- La única conexión a internet que la app hace por su cuenta (la voz, si se pide, baja una vez su reconocedor: ver 0007) es, al abrir y sin presentar, preguntar a las Releases de GitHub si hay una versión nueva. Si la hay, una línea en el panel y un clic: baja, instala, reinicia y muestra qué cambió. Se apaga en Ajustes. No hay telemetría.
- `versebeam --actualizar` hace lo mismo sin abrir el panel. `VERSEBEAM_ACTUALIZAR_DE=carpeta` usa una carpeta local en vez de GitHub, para probar.
- `release.yml` son dos trabajos: `armar` compila y corre las herramientas sin permiso para publicar, y `publicar` solo sube lo que quedó armado, después de comprobar los SHA-256. Las acciones de GitHub van por su código exacto y las herramientas por su versión; `cargo xtask reglas` falla si una acción va por etiqueta.
- Firma: la solicitud a SignPath Foundation está lista (`docs/firma.md`) y el paso de firma de `release.yml` queda apagado hasta que la aprueben.
