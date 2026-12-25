# Versebeam y otros programas

Lo arma `cargo xtask comparar`; no se edita a mano. Lo de Versebeam se mide; lo de los demás se leyó en su sitio, su manual o su código, **sin instalarlos**. En negrita, lo mejor de cada fila. «sin dato»: no lo encontramos, y no cuenta ni a favor ni en contra. ᶜ: leído en su código, no probado.

Datos de los demás: 2026-12-21.

| | Versebeam 0.5.0 | [FreeShow](https://freeshow.app/) 1.6.8 | [OpenLP](https://openlp.org/) 3.1.7 | [Quelea](https://quelea.org/) 2027.0 | [EasyWorship](https://easyworship.com/) 8.1.120 | [ProPresenter](https://www.renewedvision.com/propresenter) 22.1 | [VideoPsalm](https://myvideopsalm.weebly.com/) 1.29 |
|---|---|---|---|---|---|---|---|
| **Costo** | | | | | | | |
| Precio por año (USD) | **0** | **0** | **0** | **0** | 210 | 289 | **0** |
| Código abierto | **sí** | **sí** | **sí** | **sí** | sin dato | sin dato | sin dato |
| Sistemas | Windows | Windows, macOS, Linux | Windows, macOS, Linux, FreeBSD | Windows, macOS, Linux | Windows, macOS | Windows, macOS | Windows |
| **Instalar** | | | | | | | |
| Instalador para Windows (MB) | **27.3** | 128.8 | 204.5 | 316.0 | sin dato | sin dato | sin dato |
| Trae una Biblia en español ya instalada | **sí** | noᶜ | no | noᶜ | sin dato | no | no |
| Pide registro o suscripción | **no** | **no**ᶜ | sin dato | **no**ᶜ | sí | sí | sin dato |
| **Proyectar un versículo** | | | | | | | |
| Entiende «jn316» | **sí** | noᶜ | noᶜ | noᶜ | sin dato | sin dato | sin dato |
| Pasos, según el manual de cada uno | F5, cita, Enter (7 teclas con «jn316») | Ctrl+F, cita, Enter | cita, Enter, elegir versículos, clic en «Send to Live» | cita, Enter, elegir el ítem, Espacio | pestaña Scriptures, cita, doble clic | View > Bibles, cita, Enter, mandar a pantalla | Alt+B, Ctrl+F, cita, Tab, Enter |
| **Qué más hace** | | | | | | | |
| Fondo de imagen propio | **sí** | **sí** | **sí** | **sí** | **sí** | **sí** | **sí** |
| Fondo de video | no | **sí** | **sí**ᶜ | **sí** | **sí** | **sí** | **sí** |
| Letras de canciones | **sí** | **sí** | **sí** | **sí** | **sí** | **sí** | **sí** |
| Control desde el teléfono | no | **sí** | **sí** | **sí** | **sí** | **sí** | no |
| Biblias para bajar desde el programa | no | **sí** | **sí** | sin dato | **sí** | **sí** | **sí** |
| Interfaz en español | **sí** | **sí** | **sí** | **sí**ᶜ | sin dato | **sí** | **sí** |

- **Solo Versebeam, entre los datos que hay:** Instalador para Windows (MB) (sin dato de 3); Trae una Biblia en español ya instaladaᶜ (sin dato de 1); Entiende «jn316»ᶜ (sin dato de 3).
- **Otros lo tienen y Versebeam no:** Fondo de video; Control desde el teléfono; Biblias para bajar desde el programa.

## Medido en Versebeam

| Prueba | Resultado |
|---|---|
| Citas entendidas a la primera | 52 de 54 |
| Las mismas, con un lector estricto («Juan 3:16» exacto) | 0 de 54 |
| Citas que no existen, avisadas | 5 de 5 |
| Teclas desde la app recién abierta hasta ver Juan 3:16 | 7 |
| De Enter a la diapositiva dibujada, p95 | 47.3 ms |
| Contraste mínimo de la letra sobre los grabados, en los 31.102 versículos | 7.48 a 1 |
| Ejecutable, con la Biblia y los grabados adentro | 37.6 MB |

Las citas y las teclas se miden en cada `cargo xtask check`. Los otros tres números son del 2026-12-22, en una sola computadora con Windows 11 y dibujando sin placa de video.

| Citas de `casos.txt` | A la primera | Entre las opciones | Mal | Lector estricto |
|---|---|---|---|---|
| pegado | 8 | 2 | 0 | 0 |
| con espacios | 7 | 0 | 0 | 0 |
| con dos puntos o punto | 13 | 0 | 0 | 0 |
| rangos y capítulos | 8 | 0 | 0 | 0 |
| como se dice | 11 | 0 | 0 | 0 |
| sin tildes o en mayúsculas | 5 | 0 | 0 | 0 |
| que no existen | 5 | 0 | 0 | 5 |

Quedan entre las opciones: «gn11», «jos19».

## Qué no dice esta comparación

- No instalamos los otros programas. No hay tiempos ni aciertos de ellos, y por eso no los comparamos en eso.
- Los casos de citas los escribimos nosotros, en español: sirven para no empeorar, no para decir quién gana.
- Los pasos no parten todos del mismo lugar: cada manual empieza donde quiere. Los de Versebeam se cuentan desde la app recién abierta.
- El tamaño del instalador de Versebeam es el de la versión 0.2.0, la última publicada cuando se midió.
- Algunas fuentes son la rama principal de un repositorio: pueden cambiar después de la fecha de arriba.
- No hay un puntaje total: una iglesia que usa videos de fondo o maneja todo desde el teléfono necesita otro programa, por bien que nos vaya acá.

## Fuentes
- Precio por año (USD): [FreeShow](https://freeshow.app/), [OpenLP](https://openlp.org/), [Quelea](https://quelea.org/), [EasyWorship](https://easyworship.com/pricing), [ProPresenter](https://www.renewedvision.com/propresenter), [VideoPsalm](https://myvideopsalm.weebly.com/).
- Código abierto: [FreeShow](https://raw.githubusercontent.com/ChurchApps/FreeShow/main/package.json), [OpenLP](https://gitlab.com/api/v4/projects/openlp%2Fopenlp?license=true), [Quelea](https://api.github.com/repos/quelea-projection/Quelea).
- Sistemas: [FreeShow](https://freeshow.app/docs/introduction), [OpenLP](https://openlp.org/), [Quelea](https://quelea-projection.github.io/docs/Installation_Instructions), [EasyWorship](https://easyworship.com/software/requirements), [ProPresenter](https://support.renewedvision.com/hc/en-us/articles/360042186713-What-are-the-minimum-system-requirements-for-ProPresenter), [VideoPsalm](https://myvideopsalm.weebly.com/download.html).
- Instalador para Windows (MB): [FreeShow](https://api.github.com/repos/ChurchApps/FreeShow/releases/latest), [OpenLP](https://get.openlp.org/3.1.7/), [Quelea](https://api.github.com/repos/quelea-projection/Quelea/releases?per_page=5).
- Trae una Biblia en español ya instalada: [FreeShow](https://raw.githubusercontent.com/ChurchApps/FreeShow/main/src/frontend/stores.ts), [OpenLP](https://manual.openlp.org/wizard.html), [Quelea](https://api.github.com/repos/quelea-projection/Quelea/contents/Quelea/bibles), [ProPresenter](https://support.renewedvision.com/hc/en-us/articles/360041814913), [VideoPsalm](https://myvideopsalm.weebly.com/how-to-get-bibles.html).
- Pide registro o suscripción: [FreeShow](https://raw.githubusercontent.com/ChurchApps/FreeShow/main/src/frontend/components/main/popups/Initialize.svelte), [Quelea](https://raw.githubusercontent.com/quelea-projection/Quelea/master/Quelea/src/main/java/org/quelea/windows/main/Main.java), [EasyWorship](https://support.easyworship.com/support/solutions/articles/24000020895), [ProPresenter](https://support.renewedvision.com/hc/en-us/articles/360042186713-What-are-the-minimum-system-requirements-for-ProPresenter).
- Entiende «jn316»: [FreeShow](https://raw.githubusercontent.com/ChurchApps/json-bible/main/lib/reference.ts), [OpenLP](https://gitlab.com/openlp/openlp/-/raw/3.1.7/openlp/plugins/bibles/lib/__init__.py), [Quelea](https://raw.githubusercontent.com/quelea-projection/Quelea/v2027.0/Quelea/src/main/java/org/quelea/data/bible/BibleReferenceParser.java).
- Pasos, según el manual de cada uno: [FreeShow](https://freeshow.app/docs/scripture), [OpenLP](https://manual.openlp.org/bibles.html), [Quelea](https://quelea-projection.github.io/docs/Showing_something_live), [EasyWorship](https://support.easyworship.com/support/solutions/articles/24000020401-scriptures), [ProPresenter](https://support.renewedvision.com/hc/en-us/articles/360041347594-Using-Bibles-in-ProPresenter), [VideoPsalm](https://myvideopsalm.weebly.com/1/post/2014/03/how-to-control-videopsalm-with-a-keyboard-without-a-mouse.html).
- Fondo de imagen propio: [FreeShow](https://freeshow.app/docs/media), [OpenLP](https://manual.openlp.org/themes.html), [Quelea](https://quelea.org/), [EasyWorship](https://support.easyworship.com/support/solutions/articles/24000020402), [ProPresenter](https://www.renewedvision.com/propresenter), [VideoPsalm](https://myvideopsalm.weebly.com/features.html).
- Fondo de video: [FreeShow](https://freeshow.app/docs/media), [OpenLP](https://gitlab.com/openlp/openlp/-/raw/3.1.7/openlp/core/lib/theme.py), [Quelea](https://quelea.org/), [EasyWorship](https://support.easyworship.com/support/solutions/articles/24000020404-videos), [ProPresenter](https://www.renewedvision.com/propresenter), [VideoPsalm](https://myvideopsalm.weebly.com/features.html).
- Letras de canciones: [FreeShow](https://freeshow.app/), [OpenLP](https://openlp.org/), [Quelea](https://quelea.org/), [EasyWorship](https://support.easyworship.com/support/solutions/articles/24000020402), [ProPresenter](https://www.renewedvision.com/propresenter), [VideoPsalm](https://myvideopsalm.weebly.com/features.html).
- Control desde el teléfono: [FreeShow](https://freeshow.app/docs/remote), [OpenLP](https://manual.openlp.org/web_remote.html), [Quelea](https://quelea-projection.github.io/docs/Mobile_Remote), [EasyWorship](https://support.easyworship.com/support/solutions/articles/24000028054-using-the-easyworship-remote-app), [ProPresenter](https://www.renewedvision.com/propresenter/remote), [VideoPsalm](https://videopsalm.org/features/).
- Biblias para bajar desde el programa: [FreeShow](https://freeshow.app/docs/scripture), [OpenLP](https://manual.openlp.org/wizard.html), [EasyWorship](https://easyworship.com/software/bibles), [ProPresenter](https://support.renewedvision.com/hc/en-us/articles/360041814913), [VideoPsalm](https://myvideopsalm.weebly.com/how-to-get-bibles.html).
- Interfaz en español: [FreeShow](https://freeshow.app/docs/features), [OpenLP](https://gitlab.com/api/v4/projects/openlp%2Fopenlp/repository/files/resources%2Fi18n%2Fes.ts?ref=3.1.7), [Quelea](https://raw.githubusercontent.com/quelea-projection/Quelea/v2027.0/Quelea/languages/es.lang), [ProPresenter](https://support.renewedvision.com/hc/en-us/articles/360060742733-Using-ProPresenter-7-in-Different-Languages), [VideoPsalm](https://myvideopsalm.weebly.com/available-translations.html).
