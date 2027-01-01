<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/lockup.svg">
    <img src="docs/lockup-claro.svg" width="380" alt="Versebeam">
  </picture>
</h1>

<p align="center">
  <strong>The whole service on the church projector, without surprises.</strong><br>
  Verses, hymns, videos and the service program. Type <code>ex208</code>, press Enter, and Exodus 20:8 fills the screen.
</p>

<p align="center">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/AugustoMelara-Dev/versebeam?color=1ec8f0"></a>
  <a href="https://github.com/AugustoMelara-Dev/versebeam/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/AugustoMelara-Dev/versebeam/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3b82f6"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4">
  <img alt="macOS 11 or later" src="https://img.shields.io/badge/macOS-11%2B-555555">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/AugustoMelara-Dev/versebeam/total"></a>
</p>

<p align="center">
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases/latest/download/Versebeam-win-Setup.exe"><strong>Download for Windows</strong></a>
  ·
  <a href="https://github.com/AugustoMelara-Dev/versebeam/releases/latest/download/Versebeam-mac.dmg"><strong>Download for Mac</strong></a>
  ·
  <a href="https://augustomelara-dev.github.io/versebeam/">Website</a>
  ·
  <a href="README.md">Español</a>
</p>

<p align="center">
  <img src="docs/proyeccion.png" alt="Exodus 20:8 on the projector in large type, next to Gustave Doré's engraving of Moses with the tables of the law">
</p>

The interface follows the computer's language: Spanish, or English for any other (`VERSEBEAM_IDIOMA=es` forces Spanish). Book names follow the Bible on screen: the King James shows “John 3:16”, a Spanish Bible “Juan 3:16”. You can type them in Spanish, English or French. Five complete Bibles are included: Reina-Valera 1909, Reina Valera Gómez, Biblia en Español Sencillo and Versión Biblia Libre in Spanish, and the King James Version in English.

## Why Versebeam

- **Fast.** Type the reference however it comes out (`jn316`, `john 3 16`, `ps 23`, `1co 13:4-7`) and Enter sends it. Hymns too: `h61`.
- **The whole service in one place.** A program in sections, with hymns, videos, PDFs and a countdown. Build it once and next week change only what changed.
- **Nothing goes out by mistake.** The projector only changes when the operator asks. Typing, searching, clicking or plugging in the cable never shows anything, and a video makes no sound until you send it. On every change, 100,000 random sequences and a test that walks every state of a service check it.
- **Readable from the back row.** Large type with a contrast of 7:1 or more on all 31,102 verses, over a Gustave Doré engraving, a dark background, a light one or your own.
- **Made for the service.** Works offline, with the projector's presenter remote, with a phone, and on one, two or three screens. If the cable comes loose, it comes back on black.
- **Free and open.** No accounts, no ads, no telemetry. MIT licensed.

## Screenshots

| The service program | A hymn, live |
|---|---|
| ![The panel: the program in sections on the left, a hymn ready in the middle and Revelation 14:12 live on the right](docs/capturas/app/vivo.webp) | ![A hymn: the stanzas in the middle, with the chorus live, and what the church sees on the right](docs/capturas/app/himno.webp) |
| **Searching while presenting** | **A video, live** |
| ![Searching "no se turbe vuestro corazon": the panel offers John 14:1 and other verses, without touching the projector](docs/capturas/app/buscar.webp) | ![A live video: the panel shows in large type how long is left](docs/capturas/app/video.webp) |
| **Engraving background** | **Dark background** |
| ![Revelation 21:4 over the engraving of the New Jerusalem](docs/capturas/grabado.jpg) | ![Revelation 14:12 on a dark background](docs/capturas/fondo-oscuro.png) |
| **Light background** | **Your color or photo** |
| ![Isaiah 66:23 on a light background](docs/capturas/fondo-claro.png) | ![John 14:3 on a blue gradient](docs/capturas/fondo-propio.png) |

## Download and install

Windows 10 or 11, or macOS 11 or later (one file for Apple silicon and Intel). On a Mac, open **[Versebeam-mac.dmg](https://github.com/AugustoMelara-Dev/versebeam/releases/latest/download/Versebeam-mac.dmg)**, drag Versebeam to Applications and open it; the first time, allow it in **System Settings → Privacy & Security → Open Anyway** ([Apple explains why](https://support.apple.com/guide/mac-help/mh40616/mac)). <kbd>Ctrl</kbd> is <kbd>⌘</kbd> there.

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
| Typing | Search: `jn316`, `john 3 16`, `ps 23`, `1co 13:4-7`, `h61`, words from the text |
| <kbd>Enter</kbd> | Send what is ready to the projector. With a list of matches, first gets the chosen one ready |
| <kbd>↓</kbd> <kbd>↑</kbd> (Page Down, Page Up, presenter remote) | Next or previous verse or stanza; with something typed, choose among the matches |
| <kbd>Esc</kbd> | Clears what you typed; if you typed nothing, black screen |
| <kbd>F8</kbd> | Always black. <kbd>Shift</kbd> <kbd>F8</kbd> brings back what was there |
| <kbd>B</kbd> or <kbd>.</kbd> (the remote's black-screen button) | Black screen and back, with the projection in front |
| <kbd>Ctrl</kbd> <kbd>Space</kbd> | Pause or resume the video |
| <kbd>Ctrl</kbd> <kbd>↓</kbd> / <kbd>Ctrl</kbd> <kbd>↑</kbd> | Gets the next or previous item of the program ready |
| <kbd>Shift</kbd> <kbd>↓</kbd> / <kbd>Shift</kbd> <kbd>↑</kbd> | Start at another verse or stanza |
| <kbd>Ctrl</kbd> <kbd>L</kbd> | Adds what is ready to the program |
| <kbd>Ctrl</kbd> <kbd>Z</kbd> | Undoes the last change to the program |
| <kbd>Ctrl</kbd> <kbd>H</kbd> | Gets what was shown before ready |
| <kbd>F7</kbd> | Hymns and songs |
| <kbd>F6</kbd> | Gets the title screen ready: church name, city and logo |
| <kbd>F5</kbd> | Open or close the projection |
| <kbd>Ctrl</kbd> <kbd>−</kbd> / <kbd>Ctrl</kbd> <kbd>+</kbd> | Smaller or larger text |
| <kbd>Ctrl</kbd> <kbd>T</kbd> | Background of the next item: engraving, dark, light or your own |
| <kbd>Ctrl</kbd> <kbd>M</kbd> | Highlights the words you typed on the projector |
| <kbd>Ctrl</kbd> <kbd>D</kbd> / <kbd>Ctrl</kbd> <kbd>B</kbd> | One or two versions at once / swap them |

## What it does

- **Program.** In sections, on the left. The **+** of each one adds verses, hymns, videos, images, PDFs, announcements or a countdown, and it understands a pasted list of references. It saves itself, and with a name you can open it again another week.
- **Right now.** No program needed: type `jn316` or `h61` and press Enter, or double-click a verse or a hymn.
- **Hymnal.** 38 hymns of the Spanish Adventist hymnal that are in the public domain come inside, with their number, lyrics and instrumental music; the words advance with the music. For the rest, pick the folder where your church keeps its lyrics (`001 Title.txt` or `.pptx`), audio (`001.mp3`) and videos. Use what you have the right to project.
- **Videos, music, images and PDFs.** From your computer. A video waits, silent, until you send it, and the screen goes black when it ends. No downloads and no YouTube: its terms do not allow public screenings.
- **This week's material.** What you downloaded these days is suggested. Nothing enters the program until you choose it.
- **Stage display.** A third screen or a tablet for whoever is speaking: the time, how long they have left, what is next and your messages.
- **Phone.** Turn it on from the menu, scan the code and type the PIN. Sending something new takes a long press. If the Wi-Fi drops, the projector does not change. It is off every time the app opens.
- **Songs and announcements.** F7. A blank line starts another screen, and "Chorus" alone repeats the chorus. **Import** adds several files at once: text or PowerPoint, one per song, or what Holyrics, OpenLP, OpenSong and ChordPro export.
- **Search by words.** Type what you remember in Spanish. Accents are optional and typos are fine. It is not always right: it found 26 of 30 phrases it had never seen.
- **Two versions.** Any two of the Bibles inside, or your own file, side by side.
- **Highlight.** Click a word on the live monitor, or drag to another, and it is marked in yellow on the projector.

## Your logo, type and background

Almost any logo works: PNG, JPG, SVG, WebP, GIF, BMP, ICO or TIFF. The app straightens it, trims the empty margin and, if it blends into the background, puts a plate behind it. The projected type is classic (serif) or modern (sans serif), aligned left or centered. For the background, pick a color or an image in Settings; the app darkens it when needed so the text stays readable.

## Listening to the preacher

**Listen** hears the microphone and gets ready the verse that is mentioned, in Spanish only. It never shows it: you still press Enter. Everything runs on that computer. The first time, it asks before downloading the recognizer ([Vosk](https://alphacephei.com/vosk/), 55 MB). It does not know the names Miqueas, Nahúm, Sofonías or Hageo: type those.

## Next to other programs

[`comparacion/RESULTADOS.md`](comparacion/RESULTADOS.md) (in Spanish) puts Versebeam beside FreeShow, OpenLP, Quelea, EasyWorship, ProPresenter and VideoPsalm, with a source for every fact. In short: Versebeam comes with a Spanish Bible and understands `jn316`; the others can play video behind the lyrics, and Versebeam cannot.

## Updates and privacy

When the app opens, and only if it is not presenting, it asks this repository's [Releases](https://github.com/AugustoMelara-Dev/versebeam/releases) whether there is a newer version. If there is, the panel says so in one line and one click installs it. It never shows on the projector, and it can be turned off in Settings. The only other internet request is the speech recognizer, once, if you ask for it. The phone remote does not use the internet: it works on the building's Wi-Fi, with a PIN, only while it is turned on. The microphone stays off until you press «Listen», and audio is never stored or sent. No telemetry.

## Build and contribute

```
git clone https://github.com/AugustoMelara-Dev/versebeam
cd versebeam/interfaz && pnpm install && pnpm build && cd ..
cargo build --release --locked -p versebeam-app
cargo xtask check
```

See [CONTRIBUTING.md](CONTRIBUTING.md) (in Spanish) and the design decisions in [`docs/adr`](docs/adr). Security issues: [SECURITY.md](SECURITY.md).

## Credits

Engravings by Gustave Doré (public domain, sources in [`laminas/CREDITOS.md`](laminas/CREDITOS.md)); Source Serif 4 and Source Sans 3 by Adobe (SIL OFL 1.1); Reina-Valera 1909, Biblia en Español Sencillo and King James (public domain); Reina Valera Gómez, © Humberto Gómez Caballero, free distribution only; Versión Biblia Libre, © Jonathan Gallagher and Shelly Barrios de Avila (CC BY-SA 4.0); hymn music with FluidR3 GM by Frank Wen (MIT); [Lucide](https://lucide.dev) icons (ISC). Details in [`LICENCIAS-DE-TERCEROS.md`](LICENCIAS-DE-TERCEROS.md). Versebeam itself is [MIT](LICENSE) licensed.

The examples are meant for Adventist churches, its main users; it works in any church. Versebeam is an independent project, not affiliated with any church or denomination.
