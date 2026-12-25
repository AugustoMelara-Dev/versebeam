<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/lockup.svg">
    <img src="docs/lockup-claro.svg" width="380" alt="Versebeam">
  </picture>
</h1>

<p align="center">
  <strong>Bible verses on the church projector, without a mouse and without surprises.</strong><br>
  Type <code>ex208</code>, press Enter, and Exodus 20:8 fills the screen.
</p>

<p align="center">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/AugustoMelara-Dev/versebeam?color=1ec8f0"></a>
  <a href="https://github.com/AugustoMelara-Dev/versebeam/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AugustoMelara-Dev/versebeam/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3b82f6"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/AugustoMelara-Dev/versebeam/total"></a>
</p>

<p align="center">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases/latest/download/Versebeam-win-Setup.exe"><strong>Download for Windows</strong></a>
  ·
  <a href="https://augustomelara-dev.github.io/versebeam/">Website</a>
  ·
  <a href="README.md">Español</a>
</p>

<p align="center">
  <img src="docs/proyeccion.png" alt="Exodus 20:8 on the projector in large type, next to Gustave Doré's engraving of Moses with the tables of the law">
</p>

The interface follows the Windows language: Spanish, or English for any other (`VERSEBEAM_IDIOMA=es` forces Spanish). Book names and the bundled Bible, the Reina-Valera 1909 (public domain), are in Spanish.

## Why Versebeam

- **Fast.** Type the reference however it comes out (`jn316`, `juan 3 16`, `sal 23`, `1co 13:4-7`) and Enter sends it. No menus, no slides to prepare.
- **Nothing goes out by mistake.** The projector only changes when the operator asks. Typing, searching, clicking or plugging in the cable never shows anything. On every change, 100,000 random sequences and a test that walks every state of a service check it.
- **Readable from the back row.** Large type with a contrast of 7:1 or more on all 31,102 verses, over a Gustave Doré engraving, a dark background, a light one or your own.
- **Made for the service.** Works offline, with the projector's presenter remote, on one or two screens. If the cable comes loose, it comes back on black.
- **Free and open.** No accounts, no ads, no telemetry. MIT licensed.

## Screenshots

| The operator panel | Searching while presenting |
|---|---|
| ![The panel: Exodus 20 on the left; on the right, what the church sees, with a highlighted phrase, and the service list](docs/panel.png) | ![Searching "no se turbe vuestro corazon": the panel offers John 14:1 and other verses, without touching the projector](docs/capturas/buscar.png) |
| **A song, live** | **What the church sees** |
| ![The hymn "Firmes y adelante": the stanzas on the left; on the right, the live one and the chorus ready to send](docs/capturas/canciones.png) | ![The first stanza of "Firmes y adelante" in large type, with title and author below](docs/capturas/estrofa.png) |
| **Engraving background** | **Dark background** |
| ![Revelation 21:4 over the engraving of the New Jerusalem](docs/capturas/grabado.jpg) | ![Revelation 14:12 on a dark background](docs/capturas/fondo-oscuro.png) |
| **Light background** | **Your color or photo** |
| ![Isaiah 66:23 on a light background](docs/capturas/fondo-claro.png) | ![John 14:3 on a blue gradient](docs/capturas/fondo-propio.png) |

## Download and install

Windows 10 or 11.

1. Download **[Versebeam-win-Setup.exe](https://github.com/AugustoMelara-Dev/versebeam/releases/latest/download/Versebeam-win-Setup.exe)**. The link always points to the latest version.
2. Run it. It installs for your user, without administrator rights, and adds a Start menu shortcut.
3. The first time, a four-step guide: your church, the background, the projector and a practice run the church does not see. You can skip it and open it again from Settings.

Prefer not to install? [Releases](https://github.com/AugustoMelara-Dev/versebeam/releases/latest) also has `Versebeam-win-Portable.zip`: unzip and run. SHA-256 sums are in `SHA256SUMS.txt`. To uninstall: Settings → Apps → Versebeam → Uninstall.

> [!NOTE]
> **"Windows protected your PC".** Until the installer is signed, Windows shows this for any new program few people have downloaded yet. Click **More info**, then **Run anyway**. Only download it from this repository or its website. Signing is in progress with [SignPath Foundation](docs/firma.md).

## Keys

| Key | What it does |
|---|---|
| <kbd>F1</kbd> | Show every key |
| <kbd>F5</kbd> | Start or stop presenting |
| Typing | Search: `jn316`, `juan 3 16`, `sal 23`, `1co 13:4-7` |
| <kbd>Enter</kbd> | Send what comes next to the projector |
| <kbd>↓</kbd> <kbd>↑</kbd> (Page Down, Page Up, presenter remote) | Next or previous verse or stanza |
| <kbd>Esc</kbd> | Clears what you typed; if you typed nothing, black screen, and Esc again brings it back |
| <kbd>F8</kbd> | Always black, even with text in the search box or Settings open |
| <kbd>B</kbd> or <kbd>.</kbd> (the remote's black-screen button) | Black screen and back, with the projection in front |
| <kbd>F7</kbd> | From the Bible to the songs, and back |
| <kbd>F6</kbd> | Title screen: church name, city and logo |
| <kbd>Ctrl</kbd> <kbd>−</kbd> / <kbd>Ctrl</kbd> <kbd>+</kbd> | Smaller or larger text |
| <kbd>Ctrl</kbd> <kbd>T</kbd> | Background: engraving, dark, light or your own |
| <kbd>Tab</kbd> | When searching by words, moves to the next match; Enter gets it ready |
| <kbd>Ctrl</kbd> <kbd>L</kbd> | Adds what is ready to the service list |
| <kbd>Ctrl</kbd> <kbd>↓</kbd> / <kbd>Ctrl</kbd> <kbd>↑</kbd> | Gets the next or previous item on the list ready |
| <kbd>Ctrl</kbd> <kbd>Z</kbd> | Gets what was shown before ready |
| <kbd>Ctrl</kbd> <kbd>M</kbd> | Highlights the words you typed on the projector; again, removes it |
| <kbd>Ctrl</kbd> <kbd>D</kbd> | One or two versions at once, from the next verse on |
| <kbd>Ctrl</kbd> <kbd>B</kbd> | Swaps the first and second version |

The projector only changes with Enter, ↓ ↑, Esc, F5, F6, F8, Ctrl − / Ctrl +, Ctrl T, Ctrl M (or a click on the live monitor, to highlight) and the remote's black-screen button. Typing (including «b» or «.» in the search box), searching, clicking the page, loading another Bible or plugging in the projector never shows anything new.

## Songs and announcements

F7 (or **Songs**) opens your church's songs. **New** asks for the title and the lyrics: a blank line starts another screen, and "Chorus" alone repeats the chorus. **Import** adds several text files at once, one per song. They are found in the same search box as the verses, by title or by a piece of the lyrics, and ↓ ↑ move between stanzas. Announcements work the same way. The app ships no lyrics: use the ones you have the right to project.

## Preparing the service

- **Search by words.** If you don't remember the reference, type what you remember in Spanish. Accents are optional and typos are fine. It is not always right: it found 26 of 30 phrases it had never seen.
- **Service list.** Copy the outline or the references and press **Paste references**: the app picks them out of the text and keeps them in order. A line with the title of one of your songs adds it too.
- **Two versions.** Open a second Bible file and each verse shows in both, side by side.
- **Highlight.** Click a word on the live monitor, or drag to another, and it is marked in yellow on the projector.

## Your logo, type and background

Almost any logo works: PNG, JPG, SVG, WebP, GIF, BMP, ICO or TIFF. The app straightens it, trims the empty margin and, if it blends into the background, puts a plate behind it. The projected type is classic (serif) or modern (sans serif), aligned left or centered. For the background, pick a color or an image in Settings; the app darkens it when needed so the text stays readable.

## Listening to the preacher

**Listen** hears the microphone and gets ready the verse that is mentioned, in Spanish only. It never shows it: you still press Enter. Everything runs on that computer. The first time, it asks before downloading the recognizer ([Vosk](https://alphacephei.com/vosk/), 55 MB). It does not know the names Miqueas, Nahúm, Sofonías or Hageo: type those.

## Next to other programs

[`comparacion/RESULTADOS.md`](comparacion/RESULTADOS.md) (in Spanish) puts Versebeam beside FreeShow, OpenLP, Quelea, EasyWorship, ProPresenter and VideoPsalm, with a source for every fact. In short: Versebeam comes with a Spanish Bible and understands `jn316`; the others have video backgrounds, and several can be controlled from a phone; Versebeam does neither.

## Updates and privacy

When the app opens, and only if it is not presenting, it asks this repository's [Releases](https://github.com/AugustoMelara-Dev/versebeam/releases) whether there is a newer version. If there is, the panel says so in one line and one click installs it. It never shows on the projector, and it can be turned off in Settings. The only other network request is the speech recognizer, once, if you ask for it. The microphone stays off until you press «Listen», and audio is never stored or sent. No telemetry.

## Build and contribute

```
git clone https://github.com/AugustoMelara-Dev/versebeam
cd versebeam
cargo build --release --locked -p versebeam
cargo xtask check
```

See [CONTRIBUTING.md](CONTRIBUTING.md) (in Spanish) and the design decisions in [`docs/adr`](docs/adr). Security issues: [SECURITY.md](SECURITY.md).

## Credits

Engravings by Gustave Doré (public domain, sources in [`laminas/CREDITOS.md`](laminas/CREDITOS.md)); Source Serif 4 and Source Sans 3 by Adobe (SIL OFL 1.1); Reina-Valera 1909 (public domain); [Lucide](https://lucide.dev) icons (ISC). Details in [`LICENCIAS-DE-TERCEROS.md`](LICENCIAS-DE-TERCEROS.md). Versebeam itself is [MIT](LICENSE) licensed.

The examples are meant for Adventist churches, its main users; it works in any church. Versebeam is an independent project, not affiliated with any church or denomination.
