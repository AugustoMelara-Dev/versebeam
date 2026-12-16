# Versebeam

[English](README.en.md)

Versículos en el proyector de la iglesia, sin mouse y sin sorpresas. Escribís `jn316`, apretás Enter y Juan 3:16 sale a pantalla completa, sobre un grabado de Gustave Doré. El panel queda en la laptop, con el capítulo entero a la vista.

![El panel del operador: a la izquierda el capítulo, a la derecha lo que ve la iglesia y lo que sigue](docs/panel.png)

![Juan 3:16 en el proyector, con el grabado de la crucifixión a la derecha](docs/proyeccion.png)

Proyecto independiente, sin relación oficial con ninguna iglesia ni denominación.

## Cómo se usa

| Tecla | Qué hace |
|---|---|
| F5 | Empieza o termina de presentar |
| Escribir | Busca: `jn316`, `juan 3 16`, `Juan 3:16`, `sal 23`, `1co 13:4-7`, `judas 5` |
| Enter | Manda al proyector lo que sigue |
| ↓ ↑ (o Av Pág, Re Pág, el control remoto) | Versículo siguiente o anterior |
| Esc | Borra el buscador; con el buscador vacío, negro, y otra vez Esc vuelve |
| B o . (el botón de negro del control remoto) | Negro y vuelve, con la proyección al frente |
| F6 | Portada: el nombre de la iglesia, la ciudad y el logo |
| Ctrl − / Ctrl + | Letra más chica o más grande |
| Ctrl T | Fondo: lámina, oscuro o claro |

El proyector solo cambia con las teclas de esta tabla que no son de búsqueda: Enter, ↓ ↑, Esc, F5, F6, Ctrl − / Ctrl +, Ctrl T y el botón de negro del control remoto. Escribir (también «b» o «.» en el buscador), buscar, hacer clic en la página, cambiar de Biblia o conectar el proyector no muestran nada nuevo. Una prueba con 100.000 secuencias al azar lo comprueba.

**La primera vez** la app pide el nombre de la iglesia, la ciudad y, si se quiere, el logo (PNG o SVG). Se puede saltar con «Ahora no» y cambiar después en Ajustes. Todo queda en esa computadora (`%APPDATA%\Versebeam`); con Exportar e Importar se pasa a otra en un solo archivo. La app no trae ningún logo.

**Pantallas.** Con un proyector conectado como pantalla extendida, la proyección va a ese monitor. Con una sola pantalla, la proyección tapa el panel y Esc lo deja ver. Si las pantallas están duplicadas, la app avisa y ofrece extenderlas. Si se desconecta el cable, la proyección se cierra y, cuando vuelve, aparece en negro.

**Idioma.** La interfaz sigue el idioma de Windows: español, o inglés para cualquier otro. `VERSEBEAM_IDIOMA=es` la fuerza en español.

## Instalar

Hace falta Windows 10 u 11. En [Releases](https://github.com/AugustoMelara-Dev/versebeam/releases) hay dos opciones:

- `Versebeam-win-Setup.exe`: se instala sin pedir permisos de administrador, deja un acceso directo y se desinstala desde «Aplicaciones instaladas».
- `Versebeam-win-Portable.zip`: se descomprime y se abre, sin instalar.

Cada archivo tiene su SHA-256 en `SHA256SUMS.txt`.

### El aviso azul de Windows

Mientras el programa no esté firmado, la primera vez Windows puede mostrar **«Windows protegió su PC»**. Es lo que muestra con cualquier programa sin firma que todavía casi nadie descargó. Hacé clic en **Más información** y después en **Ejecutar de todas formas**. Bajalo solo de este repositorio, o compilalo vos mismo.

## Privacidad

Versebeam no manda datos a ningún lado y no tiene telemetría. La única conexión a internet es una: al abrir, si no se está presentando, pregunta a las Releases de este repositorio si hay una versión nueva. Si la hay, el panel lo dice en una línea y un clic la instala. Nunca aparece mientras se presenta, nunca en el proyector, y sin internet no pasa nada. Se apaga en Ajustes → «Avisar cuando haya una versión nueva».

## Otra Biblia

Viene con la Reina-Valera 1909, que es de dominio público. El nombre de la versión en la página abre otro archivo, en uno de estos formatos:

**Texto (UTF-8).** Un versículo por línea: la cita, un tabulador y el texto. Las líneas vacías y las que empiezan con `#` se saltean. `#nombre:` le pone nombre a la versión.

```
#nombre: Mi versión
Génesis 1:1	En el principio crió Dios los cielos y la tierra.
Juan 3:16	Porque de tal manera amó Dios al mundo…
```

**USFX** (XML), el que publican muchos proyectos de Biblias libres.

Si el archivo tiene un error, la app dice qué está mal y sigue con la Biblia que tenía. Usá solo versiones que tengas derecho a usar.

## Compilar y colaborar

Ver [CONTRIBUTING.md](CONTRIBUTING.md). En corto:

```
cargo build --release --locked -p versebeam
cargo xtask check
```

## Créditos

- Grabados: Gustave Doré, *La Sainte Bible* (1866) y la Biblia de 1874; dominio público. Cada lámina, con su fuente, en [`laminas/CREDITOS.md`](laminas/CREDITOS.md).
- Fuentes: Source Serif 4 y Source Sans 3, de Adobe (SIL Open Font License 1.1).
- Texto: Reina-Valera 1909, dominio público.
- Iconos: [Lucide](https://lucide.dev) (ISC).

El detalle de cada licencia está en [`LICENCIAS-DE-TERCEROS.md`](LICENCIAS-DE-TERCEROS.md). El código de Versebeam va con licencia MIT (`LICENSE`).
