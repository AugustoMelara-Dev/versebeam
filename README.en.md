# Versebeam

[Español](README.md)

Bible verses on the church projector, without a mouse and without surprises. Type `jn316`, press Enter, and John 3:16 fills the projector over a Gustave Doré engraving. The operator panel stays on the laptop, with the whole chapter in view.

![The operator panel: the chapter on the left, what the church sees and what comes next on the right](docs/panel.png)

The interface follows the Windows language: Spanish, or English for any other (`VERSEBEAM_IDIOMA=es` forces Spanish). Book names and the bundled Bible, the Reina-Valera 1909 (public domain), are in Spanish. It is an independent project, not affiliated with any church or denomination.

## Keys

| Key | What it does |
|---|---|
| F5 | Start or stop presenting |
| Typing | Search: `jn316`, `juan 3 16`, `sal 23`, `1co 13:4-7` |
| Enter | Send what comes next to the projector |
| ↓ ↑ (Page Down, Page Up, presenter remote) | Next or previous verse |
| Esc | Clears the search box; when it is empty, black screen, and Esc again brings it back |
| B or . (the remote's black-screen button) | Black screen and back, with the projection in front |
| F6 | Title screen: church name, city and logo |
| Ctrl − / Ctrl + | Smaller or larger text |
| Ctrl T | Background: engraving, dark or light |

The projector only changes with the non-search keys in this table: Enter, ↓ ↑, Esc, F5, F6, Ctrl − / Ctrl +, Ctrl T and the remote's black-screen button. Typing (including «b» or «.» in the search box), searching, clicking the page, loading another Bible or plugging in the projector never shows anything new. A test with 100,000 random sequences checks it.

## Install

Windows 10 or 11. [Releases](https://github.com/AugustoMelara-Dev/versebeam/releases) has `Versebeam-win-Setup.exe` (no administrator rights needed, uninstalls from Installed apps) and `Versebeam-win-Portable.zip`. SHA-256 sums are in `SHA256SUMS.txt`.

## Privacy

No telemetry, no data sent anywhere. The only network request: when the app opens and is not presenting, it asks this repository's Releases whether there is a newer version. The notice never appears while presenting or on the projector, and it can be turned off in Settings.

## Build and contribute

See [CONTRIBUTING.md](CONTRIBUTING.md) (in Spanish):

```
cargo build --release --locked -p versebeam
cargo xtask check
```

## Credits

Engravings by Gustave Doré (public domain, sources in [`laminas/CREDITOS.md`](laminas/CREDITOS.md)); Source Serif 4 and Source Sans 3 by Adobe (SIL OFL 1.1); Reina-Valera 1909 (public domain); [Lucide](https://lucide.dev) icons (ISC). Versebeam itself is MIT licensed.
