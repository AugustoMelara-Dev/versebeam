# 6. Instalador, actualizaciones y una sola conexión

Estado: aceptada.

## Decisión

- El `.exe` lleva adentro el runtime de C (`+crt-static`): abre en una PC sin el «Visual C++ Redistributable». `cargo xtask check` lee la tabla de imports y falla si aparece `VCRUNTIME140.dll`.
- Velopack (MIT) arma un `Setup.exe` que instala sin permisos de administrador, con acceso directo y desinstalador, y un `.zip` portable. Lo hace `release.yml` al subir un tag `vX.Y.Z`, con los SHA-256 y un borrador de Release con las notas del CHANGELOG.
- La única conexión a internet de la app es, al abrir y sin presentar, preguntar a las Releases de GitHub si hay una versión nueva. Si la hay, una línea en el panel y un clic: baja, instala, reinicia y muestra qué cambió. Se apaga en Ajustes. No hay telemetría.
- `versebeam --actualizar` hace lo mismo sin abrir el panel. `VERSEBEAM_ACTUALIZAR_DE=carpeta` usa una carpeta local en vez de GitHub, para probar.
- Firma: la solicitud a SignPath Foundation está lista (`docs/firma.md`) y el paso de firma de `release.yml` queda apagado hasta que la aprueben.
