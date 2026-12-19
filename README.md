# Putz – Frühjahrsputz für Windows

Putz räumt deinen Windows-PC in einem Durchgang auf: Programme aktualisieren, alte Downloads in den Papierkorb legen, Temp leeren, die Speicheroptimierung einschalten und die Windows-Komponenten bereinigen. Jeder Schritt lässt sich einzeln an- und abwählen.

**Autor:** [niramaze](https://github.com/niramaze) · **Webseite:** [niramaze.ch](https://niramaze.ch) · **Lizenz:** CC BY 4.0 (siehe [NOTICE.txt](NOTICE.txt))

## Download und Installation

1. Lade `putz-1.0.0.exe` von der [Downloadseite](https://niramaze.ch/downloads/putz/) oder aus den [Releases](https://github.com/niramaze/putz/releases).
2. Doppelklick. Windows meldet beim ersten Start „Der Computer wurde durch Windows geschützt“: auf **Weitere Informationen** → **Trotzdem ausführen** klicken. Das liegt daran, dass die Datei nicht mit einem kostenpflichtigen Zertifikat signiert ist.
3. Im Fenster **Installieren** klicken. Es werden keine weiteren Fragen gestellt.
4. Danach gibt es einen Eintrag **Putz** im Startmenü.

## Benutzung

Start über das Startmenü. Windows fragt **einmal** nach Administratorrechten (für die Windows-Komponenten). Danach:

- Wähle, was laufen soll. Die Standardauswahl ist sicher.
- **Papierkorb leeren** und **Programme schliessen** sind standardmässig aus, weil sie Daten endgültig oder ungespeichert beenden können.
- Der Neustart wird nie automatisch ausgelöst. Nach dem Lauf erscheint der Knopf **Jetzt neu starten**, falls Windows ihn braucht.

## Updates

Putz prüft über **Nach Updates suchen**, ob es eine neuere Version gibt. Alle bisherigen Versionen stehen zur Auswahl, auch ältere. Eine Version wird nur installiert, wenn du den Knopf klickst. Jede Datei wird vor dem Einsetzen mit einer SHA-256-Prüfsumme geprüft.

## Was genau gelöscht wird

| Schritt | Was passiert |
|---|---|
| Downloads | Dateien im Ordner `Downloads`, deren letzte Änderung älter als 3 Monate ist, wandern in den Papierkorb (wiederherstellbar). |
| Temp | Inhalt des Benutzer-Temp-Ordners wird gelöscht. Gerade benutzte Dateien bleiben. |
| Papierkorb | Endgültig, nur wenn du es ankreuzt. |
| Speicheroptimierung | Windows räumt künftig selbst den Temp-Ordner auf. |
| Komponentenbereinigung | `DISM /StartComponentCleanup`. Entfernt überholte Windows-Komponenten, Updates bleiben deinstallierbar. |

## Selbst bauen

Voraussetzung: [Rust](https://rustup.rs) (MSVC-Toolchain unter Windows).

```powershell
git clone https://github.com/niramaze/putz
cd putz
cargo build --release
```

Die fertige Datei liegt danach unter `target\release\putz.exe`.

## Credits

Copyright © 2026 niramaze. Lizenz CC BY 4.0: Weiterverwendung und Veränderung sind erlaubt, solange die Namensnennung (niramaze, Link auf https://github.com/niramaze und https://niramaze.ch) und der Lizenzhinweis erhalten bleiben. Forks müssen angeben, was sie verändert haben. Details in [NOTICE.txt](NOTICE.txt).
