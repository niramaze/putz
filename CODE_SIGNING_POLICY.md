# Code Signing Policy – Putz

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## Projekt

- Projekt: Putz (Windows-Frühjahrsputz), https://github.com/niramaze/putz
- Lizenz: MIT (siehe [LICENSE](LICENSE))
- Autor und Betreuer: niramaze (https://github.com/niramaze)

## Was signiert wird

- Nur die offiziellen Release-Dateien `putz-<version>.exe`, gebaut aus diesem öffentlichen Repository über GitHub Actions.
- Keine manuell erstellten oder fremden Binärdateien werden signiert.
- **Stand:** Bis zur Freigabe durch SignPath sind die Releases **unsigniert**. Der Workflow baut und veröffentlicht sie trotzdem. Sobald die Signierung aktiv ist, wird dies hier und im Release-Hinweis vermerkt.

## Rollen

- **Autor und Freigabe:** niramaze (einziges Teammitglied). Freigaben laufen über Pull Requests, die der Autor selbst prüft.
- Alle Personen mit Schreib- oder Signierrechten nutzen Multi-Faktor-Authentifizierung für GitHub und SignPath.

## Ablauf

1. Änderungen erfolgen über Pull Requests im öffentlichen Repository.
2. Ein Release entsteht per Git-Tag (z. B. `v1.0.1`). GitHub Actions baut die .exe aus genau diesem Stand.
3. Die .exe wird von SignPath signiert und als Release-Datei angehängt.
4. Die SHA-256-Prüfsumme wird im Release (`putz-<version>.exe.sha256`) veröffentlicht. Die Versionsliste `versionen.json` auf https://niramaze.ch/downloads/putz/ wird von Hand mit dieser Prüfsumme aktualisiert.

## Datenschutz und Netzwerk

Putz sendet keine Nutzerdaten. Die einzige Netzverbindung ist die Abfrage der Versionsliste auf https://niramaze.ch/downloads/putz/versionen.json und der Download einer gewählten Version. Jede Datei wird vor dem Einsetzen mit SHA-256 geprüft.

## Meldung von Problemen

Sicherheitsprobleme bitte über ein GitHub-Issue oder direkt an niramaze melden (Kontakt über https://niramaze.ch). Eine signierte Datei, die sich als schädlich herausstellt, wird sofort aus den Releases entfernt und im Release-Hinweis angegeben.

## Haftung

Die Software wird wie beschrieben ohne Gewähr bereitgestellt (MIT). SignPath Foundation übernimmt keine Haftung für Schäden durch die signierte Software.
