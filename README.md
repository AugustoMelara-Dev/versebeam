# Versebeam

Versículos en el proyector de la iglesia, sin mouse y sin sorpresas. Escribís `jn316`, apretás Enter y Juan 3:16 sale a pantalla completa en el proyector. El panel queda en la laptop, como la vista del presentador.

![Versebeam: a la izquierda el panel del operador, a la derecha lo que ve la iglesia](docs/versebeam.gif)

*El GIF es la app de verdad, dibujada sin pantalla: a la izquierda el panel, a la derecha el proyector. Se rehace con `cargo run --release -p versebeam --example gif`.*

Proyecto independiente, sin relación oficial con la Iglesia Adventista del Séptimo Día.

## Cómo se usa

| Tecla | Qué hace |
|---|---|
| F5 | Empieza o termina de presentar |
| Escribir | Busca: `jn316`, `juan 3 16`, `Juan 3:16`, `sal 23`, `1co 13:4-7`, `judas 5` |
| Enter | Manda al proyector lo que está en **Listo** |
| ↓ ↑ (o Av Pág, Re Pág, el control remoto) | Versículo siguiente o anterior |
| Esc | Negro; otra vez Esc, vuelve |
| F6 | Portada: el nombre de la iglesia y la ciudad |
| Ctrl − / Ctrl + | Letra más chica o más grande |
| Ctrl T | Fondo claro u oscuro |

Al proyector solo llega lo que el operador manda con Enter, F6, ↓ ↑ o Esc. Escribir, buscar, cambiar de Biblia o conectar el proyector no muestran nada nuevo.

**Portada.** La primera vez que se aprieta F6, el panel pide el nombre de la iglesia, la ciudad y, si se quiere, un logo propio en PNG. Se guarda en esa computadora (`%APPDATA%\Versebeam`). Para cambiarlo, clic derecho en «Portada». La app no trae ningún logo.

**Pantallas.** Con un proyector conectado como pantalla extendida, la proyección va a ese monitor. Con una sola pantalla, la proyección tapa el panel y Esc lo deja ver. Si las pantallas están duplicadas, la app avisa antes y ofrece extenderlas. Si se desconecta el cable, la proyección se cierra y, cuando vuelve, aparece en negro.

## Descargar o compilar

Hace falta Windows 10 u 11. El `.exe` es portable: no se instala, se abre. Trae todo lo que necesita: no pide el «Visual C++ Redistributable».

### El aviso azul de Windows

El `.exe` no está firmado: firmarlo cuesta un certificado que se paga cada año. Por eso, la primera vez que lo abrís, Windows puede mostrar una ventana azul que dice **«Windows protegió su PC»**. No es un error ni un virus encontrado: es lo que Windows muestra con cualquier programa sin firma que todavía casi nadie descargó.

Para abrirlo:

1. En la ventana azul, hacé clic en **Más información**.
2. Abajo aparece **Ejecutar de todas formas**: hacé clic ahí.

Windows recuerda la respuesta y no lo vuelve a preguntar para ese archivo. Si el botón no aparece, hacé clic derecho en `versebeam.exe` → **Propiedades** → marcá **Desbloquear** → **Aceptar**, y abrilo de nuevo.

Bajalo solo de este repositorio. Si querés, compilalo vos mismo con los pasos de abajo: sale el mismo programa.

### Compilar

Para compilarlo: Rust 1.88 o más nuevo y las Build Tools de Visual Studio (con el SDK de Windows).

```
git clone <este repositorio>
cd versebeam
cargo build --release --locked -p versebeam
target\release\versebeam.exe
```

Para verificar todo (formato, clippy, pruebas, guion de culto, capturas y tamaño): `pwsh -NoProfile -File scripts/check.ps1`.

## Otra Biblia

Viene con la Reina-Valera 1909, que es de dominio público. «Cambiar Biblia» abre un archivo en uno de estos dos formatos:

**Formato de texto (UTF-8).** Un versículo por línea: la cita, un tabulador y el texto. Las líneas vacías y las que empiezan con `#` se saltean. `#nombre:` le pone nombre a la versión.

```
#nombre: Mi versión
Génesis 1:1	En el principio crió Dios los cielos y la tierra.
Juan 3:16	Porque de tal manera amó Dios al mundo…
```

**Formato USFX** (XML), el que publican muchos proyectos de Biblias libres: `<book id="JHN">`, `<c id="3"/>`, `<v id="16"/>`texto`<ve/>`.

Si el archivo tiene un error, la app dice qué está mal (en el formato de texto, en qué línea) y sigue usando la Biblia que tenía. Cada versículo puede tener hasta 2.000 letras, y solo letras latinas, griegas o cirílicas, porque son las que tienen las fuentes de la app. Usá solo versiones que tengas derecho a usar.

## Licencias

El código va con licencia MIT (`LICENSE`). Las fuentes Inter y Noto Serif van con la SIL Open Font License, y el texto de la Reina-Valera 1909 es de dominio público. El detalle está en [`LICENCIAS-DE-TERCEROS.md`](LICENCIAS-DE-TERCEROS.md).
