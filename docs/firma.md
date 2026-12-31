# Code signing policy / Política de firma

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## Qué se firma

Solo `versebeam.exe` y el instalador `Versebeam-win-Setup.exe` que arma el flujo
`release.yml` a partir de un tag `vX.Y.Z` de este repositorio. Nada se firma a mano
ni desde la computadora de nadie.

## Quién

- Mantenedor y aprobador de cada firma: el dueño del repositorio (único mantenedor).
- Autores: quienes figuran en el historial de git. Todo cambio entra por pull request
  revisado por el mantenedor.

## Privacidad

Versebeam no manda datos a ningún lado. Se conecta para dos cosas: al abrir, la consulta
a las Releases de este repositorio para saber si hay una versión nueva (se apaga en
Ajustes) y, si el usuario lo pide, la bajada del reconocedor de voz. El control desde el celular
usa solo el wifi del salón y está apagado hasta que se lo enciende. Ver «Privacidad» en el README.

## Estado

Solicitud preparada, sin enviar. El paso de firma de `release.yml` está apagado
(`if: false`) hasta que SignPath Foundation la apruebe.

### Para enviar la solicitud (lo hace el dueño)

1. Hacer público el repositorio y publicar una primera Release sin firmar.
2. Completar el formulario de <https://signpath.org/apply> con:
   - Proyecto: Versebeam, licencia MIT, repositorio público en GitHub.
   - Artefactos: `versebeam.exe` y `Versebeam-win-Setup.exe`, armados por GitHub Actions.
   - Esta página como «code signing policy».
3. Cuando aprueben: crear la organización en SignPath, cargar los secretos
   `SIGNPATH_API_TOKEN` y `SIGNPATH_ORGANIZATION_ID` en el repositorio, y cambiar el
   paso «Firmar el .exe» de `release.yml` por la acción `signpath/github-action-submit-signing-request`.
