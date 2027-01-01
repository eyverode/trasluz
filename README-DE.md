<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>Dein Hintergrundbild scheint überall durch.</strong></p>
  <p>Das Aussehen von macOS 27 Golden Gate für GNOME unter Arch, Ubuntu und Debian: Desktop, Notes, Chrome und die Tastenkürzel für den Alltag.</p>
  <p><sub>Früher Bisel. <a href="#umstieg-von-bisel">Was sich für dich ändert.</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="Neueste Version"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="Downloads"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="Plattformen">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="Lizenz: MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">Website</a> ·
    <a href="https://eyver.top/trasluz/#film">Film ansehen</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#funktionen">Funktionen</a> ·
    <a href="#bedienung">Bedienung</a> ·
    <a href="#kompatibilität">Kompatibilität</a> ·
    <a href="#zurücksetzen">Zurücksetzen</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">Probleme melden</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · Deutsch · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz. Dein Hintergrundbild scheint überall durch: das Aussehen von macOS für Arch, Ubuntu und Debian" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## Warum Trasluz

Wer GNOME von Hand wie einen Mac aussehen lassen will, sucht sich ein Theme, Symbole, Mauszeiger, Schriften und viele Erweiterungen zusammen, jedes auf seiner eigenen Seite und passend zur eigenen GNOME-Version. Hier reicht eine Zeile, und eine zweite macht alles rückgängig.

| | Trasluz | Von Hand |
| --- | --- | --- |
| Installieren | **Eine Zeile im Terminal** | Theme, Symbole, Mauszeiger, Schriften und jede Erweiterung einzeln |
| Deine GNOME-Version | **Wählt selbst, was von 42 bis 51 läuft** | Du prüfst jede Erweiterung |
| Aktualisieren | **Eine Zeile, und deine Änderungen bleiben** | Jedes Teil für sich |
| Zurücksetzen | **Eine Zeile, und die alten Einstellungen sind wieder da** | Das, woran du beim Sichern gedacht hast |
| Notizen, Bildbearbeitung und Screenshot-Leiste | **Enthalten** | Gehören zu keinem Theme |
| Jedes Teil selbst wählen | Theme-Optionen, und was du entfernst, bleibt entfernt | **Alles, was du willst** |

<sub>Beim ersten Mal sichert das Installationsprogramm außerdem das ganze System mit Timeshift, sofern auf der Festplatte Platz ist. Was welches System bekommt, steht unter [Kompatibilität](#kompatibilität).</sub>

## Inhalt

- [Warum Trasluz](#warum-trasluz)
- [Funktionen](#funktionen)
- [Demo](#demo)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Bedienung](#bedienung)
- [Aktualisieren](#aktualisieren)
- [Kompatibilität](#kompatibilität)
- [Zurücksetzen](#zurücksetzen)
- [Aus dem Quellcode bauen](#aus-dem-quellcode-bauen)
- [Hinweise](#hinweise)
- [Mitmachen](#mitmachen)
- [Lizenz](#lizenz)
- [Danksagungen](#danksagungen)
- [Sterne-Verlauf](#sterne-verlauf)

## Funktionen

| Bereich | Was du bekommst |
|---|---|
| Aussehen | MacTahoe-Theme für Shell und GTK, die Symbole und Ordner von macOS 27 in Hell und Dunkel, die Mauszeiger von macOS 27, SF Pro und SF Mono sowie eine blaue Akzentfarbe. Hell und Dunkel folgen dem Schalter „Dunkler Stil“ und blenden über den ganzen Bildschirm |
| Hintergrundbild | Zwei eigene, Golden Gate und Iridescence, jeweils hell und dunkel |
| Firefox | Die abgerundete Symbolleiste, die Tabs und Menüs von macOS 27, mit den drei Fensterknöpfen links |
| Obere Leiste | Links das Systemmenü und die Menüs der Anwendung, rechts Uhr und Benachrichtigungen, Menüs aus Glas. Über einem hellen Hintergrund wird die Schrift schwarz |
| Kontrollzentrum | Die Schnelleinstellungen angeordnet wie im Kontrollzentrum von macOS. Jeder Schalter ist eine einzige Kapsel, im eingeschalteten Zustand ganz blau: Der Pfeil öffnet das Menü, der Rest schaltet ein oder aus |
| Dock | Animiert, mit Dateien, Notes, Chrome, Terminal, Downloads, Papierkorb und dem Anwendungsraster |
| Widgets | Kalender, Uhr, Akku und Wetter auf dem Schreibtisch, die zu Glas werden, solange du in einem Fenster arbeitest. Das Wetter erscheint, sobald in GNOME Wetter ein Ort eingerichtet ist. Auf dem Hauptbildschirm lassen sie sich ziehen: Jedes rastet an der nächsten Stelle eines Gitters ein und bleibt dort. Ein Rechtsklick entfernt es |
| Schreibtischsymbole | Die Dateien deines Schreibtisch-Ordners und deine Laufwerke, von rechts oben angeordnet. Bei gedrückter Maustaste ziehst du, um mehrere auszuwählen. Unter Arch ergänzt das Installationsprogramm die Erweiterung, die sie anzeigt |
| Anwendungen | Dateien, Einstellungen, Systemüberwachung und die anderen GTK-4-Fenster mit den Formen und Farben von macOS 27 und durchscheinender Seitenleiste, hell und dunkel. Jeder Dialog, ob von Anwendungen oder vom System, ist eine Glasscheibe mit Kapselknöpfen: die Hauptantwort in Blau, die löschende in Rot. Die Einstellungen des Terminals haben einen Regler für die Deckkraft. VLC wird ebenfalls installiert |
| Fenster | Knöpfe links, auch in Telegram, das seine Titelleiste selbst zeichnet, abgerundete Ecken in allen Anwendungen, Wunderlampen-Effekt beim Minimieren, Mission Control, ein Fensterkarussell mit <kbd>Alt</kbd>+<kbd>Tab</kbd> und Suche mit <kbd>Strg</kbd>+<kbd>Super</kbd>+<kbd>Leertaste</kbd> |
| Sperrbildschirm | Ab GNOME 46 zeigt <kbd>Super</kbd>+<kbd>L</kbd> oben Datum und Uhrzeit und unten dein Bild mit dem Passwortfeld, über deinem Hintergrund. Das Passwort verlangt weiterhin GNOME: Weder es noch die Zeit bis zur Sperre ändern sich |
| Terminal | Unter Arch bekommt Console das Beste aus Windows Terminal: Tabs mit Namen und Farbe, geteilte Bereiche, eine Befehlspalette, eine Tastatur für alle Bereiche und geschlossene Tabs, die zurückkommen. |
| Extras | Verlauf der Zwischenablage, Fensteranordnungen, Verbindung zum Telefon, Scrollen mit der Mausradtaste, neue Dokumente direkt aus Dateien |
| Ebenfalls gestaltet | Anmeldebildschirm, Flatpak-Anwendungen, das Terminal und die Lautstärkeanzeige oben rechts; die Leertaste zeigt eine Vorschau der Datei. Alle Varianten des Themes findest du in den Optimierungen |

### Notes

Eine eigene Notiz-App, gestaltet wie Notizen von macOS. Sie öffnet sich dort, wo du aufgehört hast, auch nach einem Absturz, und fragt nie, ob du speichern willst. Ordner, Schlagwörter, Checklisten, Tabellen, Bilder, Zeichnen mit Füller, Bleistift, Marker und Radierer, Suche und `.txt`-Dateien, die sich darin statt im Texteditor des Systems öffnen. Zieh an einer leeren Stelle außerhalb der Notiz, um das Fenster zu verschieben. Alles bleibt auf deinem Rechner.

<p align="center">
  <img src=".github/shots/notes.gif" alt="Zwei Notizen werden geschrieben, jede in ihrem Tab" width="100%">
</p>

### Photos

Bilder (JPEG, PNG, WebP, BMP und TIFF) öffnen sich per Doppelklick in Photos. Willst du einen anderen Betrachter, wähle ihn in Dateien unter *Öffnen mit…*: Aktualisierungen lassen ihn in Ruhe. GIFs öffnen sich weiter in deinem bisherigen Betrachter, weil Photos nur das erste Einzelbild zeigt.

In Photos kannst du zuschneiden, geraderücken und drehen, Licht und Farbe anpassen, einen Filter wählen, darauf zeichnen, Objekte entfernen, den Hintergrund weichzeichnen oder austauschen und Licht hinzufügen. Für das Entfernen von Objekten, den Hintergrund und die Lichter laufen KI-Modelle auf deinem Rechner: Beim ersten Mal fragt Photos vor dem Herunterladen und nennt die Größe. Deine Bilder verlassen den Rechner nie. *Revert* holt auch nach dem Speichern das Original zurück.

*Format* speichert das Bild als JPEG, PNG, WebP, TIFF oder BMP neben dem Original, das bleibt, wie es ist. In Dateien erledigt *Convert to* dasselbe, ohne etwas zu öffnen, mit mehreren Dateien auf einmal und auch mit Videos (MP4, MOV, MKV, WebM oder nur der Ton als MP3) und Tondateien (MP3, M4A, WAV, FLAC, OGG). Ein Video, das schon ins neue Format passt, wird in Sekunden ohne Qualitätsverlust kopiert; die übrigen werden neu kodiert, mit Fortschrittsbalken und Abbrechen-Knopf. Transparente Stellen werden in JPEG und BMP weiß, und von animierten Bildern wird nur das erste Einzelbild umgewandelt.

<p align="center">
  <img src=".github/shots/convert.gif" alt="Drei Bilder werden ausgewählt und über das Menü von Dateien in JPEG umgewandelt" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="Der Löffel im Bild wird eingekreist und entfernt, danach folgt ein Filter" width="100%">
</p>

### Chrome

Auf 64-Bit-PCs (amd64) installiert Trasluz Google Chrome aus der signierten Paketquelle von Google, macht ihn zum Standardbrowser und gibt ihm über das GTK-Theme Farben im Stil von Safari, hell und dunkel. Deine Chrome-Profile bleiben unberührt. Chrome behält seine eigenen Formen und Knöpfe, eine Safari-Kopie wird daraus also nicht. Auf ARM bleibt dein Browser.

<p align="center">
  <img src=".github/shots/chrome.gif" alt="Chrome mit der Startseite und einem neuen Tab" width="100%">
</p>

### Screenshot-Leiste

<kbd>Super</kbd>+<kbd>Umschalt</kbd>+<kbd>S</kbd> öffnet eine Leiste aus Glas: Rechteck, freie Form, Fenster oder ganzen Bildschirm ausschneiden, aufnehmen, eine Farbe abgreifen oder den Text aus einem Bild kopieren. Die Leiste schließt sich sofort und legt das Ergebnis in die Zwischenablage und unter *Bilder/Bildschirmfotos* oder *Videos/Aufzeichnungen* ab.

Sie merkt sich deine letzte Aktion: Öffne sie und drücke <kbd>Eingabe</kbd> oder <kbd>Leertaste</kbd>, um sie zu wiederholen. Um einen Ausschnitt mit Stift, Textmarker, Linien, Pfeilen, Rechtecken und Ellipsen zu markieren, wähle in der Benachrichtigung *Draw on it* oder schalte in der Leiste *Draw after the snip* ein. In den Optionen legst du fest, ob kopiert und gespeichert wird.

Verdeckt die Leiste, was du ausschneiden willst, zieh sie an einer Stelle ohne Knöpfe weg; beim nächsten Öffnen erscheint sie wieder am gewohnten Platz. Oder aktiviere in den Optionen *Hide the bar until the pointer is near*: Dann bleibt nur ein kleiner Griff, und die Leiste kommt zurück, sobald du dich näherst.

<p align="center">
  <img src=".github/shots/snip.gif" alt="Ein Rechteck wird ausgeschnitten: Die Leiste schließt sich, die Benachrichtigung bietet das Zeichnen an, und eine Ellipse und ein Pfeil markieren den Löffel" width="100%">
</p>

### Liquid Glass und Symbole

Ab GNOME 46 schaltest du unter *Einstellungen > Darstellung* Liquid Glass für Fenster, Dock, Menüs und Widgets ein oder aus. Es zeigt, was wirklich dahinter liegt, auch andere Fenster. Wähle *Transparent* oder *Getönt* und stell die Weichzeichnung ein (Standard: 30). Unter *Symbole und Widgets* wählst du mit *Getönt* eine Farbe oder übernimmst die Akzentfarbe des Systems. Ubuntu 22.04 behält sein bisheriges Aussehen.

Wähle unter *Darstellung* **MacTahoe**, um das passende Paar aus Tag- und Nachtbild zu bekommen. Voreingestellt ist Golden Gate. Kalender, Rechner und andere GTK-4-Fenster übernehmen die Glaseinstellungen auch im geöffneten Zustand. In Dateien bleibt die Dateiliste deckend, die Seitenleiste ist aus Glas. Anwendungen, die ihren Hintergrund selbst zeichnen, können deckend bleiben. Der Rechner startet in einem kompakten Grundfenster, sofern du noch keine Größe oder keinen eigenen Starter gespeichert hast.

Auf unterstützten Versionen aktiviert das Installationsprogramm außerdem [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/), [Space Bar](https://extensions.gnome.org/extension/5090/space-bar/), [Vitals](https://extensions.gnome.org/extension/1460/vitals/) und [Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/). Scrolle über den Arbeitsflächennummern, um die Arbeitsfläche zu wechseln.

<p align="center">
  <img src=".github/shots/glass.gif" alt="Liquid Glass wird in den Einstellungen aus- und eingeschaltet, und die Symbole im Dock wechseln die Farbe" width="100%">
</p>

### Terminal

Unter Arch bekommt Console das Beste aus Windows Terminal. <kbd>F2</kbd> benennt den Tab um, und <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>P</kbd> öffnet eine Palette mit allen Befehlen: Farben, geteilte Bereiche oder Tippen in allen Bereichen gleichzeitig. Die Tasten stehen unter [Bedienung](#bedienung).

<p align="center">
  <img src=".github/shots/terminal.gif" alt="Zwei Tabs werden benannt, eine Farbe aus der Palette, drei Bereiche und ein Befehl, in allen zugleich getippt" width="100%">
</p>

### Fenster und Anordnungen

<kbd>Super</kbd>+<kbd>Z</kbd> bietet Hälften, Drittel, Viertel und mehr an; du kannst ein Fenster auch an eine Seite oder in eine Ecke ziehen. Ziehst du es an den oberen Rand über die Uhr, erscheinen dort die Anordnungen: Geh nach unten, um eine zu wählen, oder lass los, um zu maximieren. <kbd>Super</kbd>+<kbd>Tab</kbd> breitet alle Fenster über dem Hintergrund aus, und beim Minimieren verschwinden sie in ihrem Symbol im Dock.

## Demo

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="Der Film zu Trasluz" width="100%"></a>
</p>

<sub>32 Sekunden, auf Englisch, mit Ton. Auf [der Website](https://eyver.top/trasluz/film/) mit Untertiteln in neun Sprachen.</sub>

## Screenshots

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="Der Desktop mit Trasluz: Golden-Gate-Hintergrund, Widgets, transparente obere Leiste und Dock" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="Das Systemmenü, das Kontrollzentrum und der Wechsel von Hell zu Dunkel" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="Die Einstellungen stellen den Desktop von Hell auf Dunkel um" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control: alle Fenster über dem Hintergrund ausgebreitet" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="Ein Fenster faltet sich in sein Dock-Symbol und kommt zurück" width="100%">
</p>

## Installation

Öffne auf deinem Desktop ein Terminal.

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

Das Skript aktualisiert das System, installiert Node.js, Python, Obsidian, GitHub CLI und weitere Werkzeuge und richtet dann den Desktop ein. Für den Desktop allein nimm die Zeile weiter unten. Google Chrome kommt aus dem AUR, das Paket baut das Skript selbst.

</details>

<details open>
<summary><b>Ubuntu und Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="Die Installationszeile im Terminal und das Banner von Trasluz" width="760">
</p>

Das Skript fragt einmal nach deinem Passwort, zeigt sein Banner und arbeitet dann allein. Am Ende startet der Rechner nach 20 Sekunden neu: Speichere vorher deine Arbeit oder drücke <kbd>Strg</kbd>+<kbd>C</kbd>, um später neu zu starten. Wenn etwas schiefgeht, sagt es, was, und startet nicht neu.

Beim ersten Mal sichert es das ganze System mit Timeshift, was einige Minuten dauern kann. Reicht der Platz auf der Festplatte nicht, sagt es das und macht ohne Sicherung weiter.

</details>

<details>
<summary><b>Deinen Browser behalten</b></summary>

Das Skript installiert auch Google Chrome und macht ihn zum Standardbrowser. So behältst du deinen:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>Ein frisches Debian 13</b></summary>

Auf einem frischen Debian 13 mit GNOME richtet die [Debian-Anleitung (Spanisch)](DEBIAN-ES.md) zusätzlich APT, Codecs, Flathub und Anwendungen ein und führt danach dasselbe Installationsprogramm aus.

</details>

## Bedienung

| Wenn du … | Dann |
| --- | --- |
| **den Bildschirm ausschneiden oder aufnehmen willst** | <kbd>Super</kbd>+<kbd>Umschalt</kbd>+<kbd>S</kbd>, und <kbd>Eingabe</kbd> wiederholt die letzte Aktion |
| **sehen willst, was du kopiert hast** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **ein Fenster anordnen willst** | <kbd>Super</kbd>+<kbd>Z</kbd>, oder zieh es an eine Seite oder in eine Ecke |
| **alle Fenster sehen willst** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **ein Foto bearbeiten willst** | Doppelklick in Dateien oder Rechtsklick und *Edit* |
| **das Format von Bildern, Videos oder Tondateien ändern willst** | Rechtsklick in Dateien und *Convert to* |
| **Glas oder Symbole ändern willst** | *Einstellungen > Darstellung*, ab GNOME 46 |
| **zwischen Hell und Dunkel wechseln willst** | Der Schalter „Dunkler Stil“ im Kontrollzentrum |
| **ein Widget entfernen willst** | Rechtsklick darauf |
| **Aktualisieren** | Die Zeile unter [Aktualisieren](#aktualisieren) |
| **alles rückgängig machen willst** | Die Zeile unter [Zurücksetzen](#zurücksetzen) |

<details>
<summary><b>Tastenkürzel</b></summary>

Die von Windows 11. Eine Taste, die du schon für ein eigenes Kürzel benutzt, bleibt deine.

| Tasten | Aktion |
|---|---|
| <kbd>Super</kbd>+<kbd>Umschalt</kbd>+<kbd>S</kbd> | Ausschneiden, aufnehmen, Text kopieren oder Farbe abgreifen |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | Verlauf der Zwischenablage · Fensteranordnungen |
| <kbd>Super</kbd>+<kbd>Pfeiltasten</kbd> | Fenster an eine Seite legen, maximieren oder zurücksetzen |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | Alle Fenster · Fensterkarussell |
| <kbd>Super</kbd>+<kbd>L</kbd> | Bildschirm sperren |
| <kbd>Super</kbd>+<kbd>D</kbd> oder <kbd>Super</kbd>+<kbd>M</kbd> | Schreibtisch anzeigen |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | Dateien · Einstellungen · Barrierefreiheit |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | Befehl ausführen · suchen |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | Benachrichtigungen · Schnelleinstellungen |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | Systemmenü · Emojis, die kopiert werden |
| <kbd>Super</kbd>+<kbd>1</kbd> bis <kbd>9</kbd> | Anwendung aus dem Dock. Mit <kbd>Umschalt</kbd> ein neues Fenster davon |
| <kbd>Strg</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Strg</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | Neue Arbeitsfläche · schließen |
| <kbd>Strg</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> und <kbd>→</kbd> | Arbeitsfläche wechseln |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | Systemüberwachung · Fenster schließen |
| <kbd>Super</kbd>+<kbd>Druck</kbd> | Den ganzen Bildschirm als Datei speichern |

Unter 22.04 haben <kbd>Super</kbd>+<kbd>A</kbd>, <kbd>Super</kbd>+<kbd>X</kbd>, <kbd>Umschalt</kbd> mit einer Zahl und <kbd>Strg</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> diese Funktionen nicht.

</details>

<details>
<summary><b>Tastenkürzel im Terminal</b></summary>

Sie funktionieren in Console unter Arch.

| Tasten | Aktion |
|---|---|
| <kbd>F2</kbd> | Tab umbenennen, auch per Doppelklick auf den Tab oder den Titel |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>P</kbd> | Befehlspalette mit allem Folgenden und mehr |
| <kbd>Alt</kbd>+<kbd>Umschalt</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Umschalt</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Umschalt</kbd>+<kbd>-</kbd> | Bereich teilen · nach rechts · nach unten |
| <kbd>Alt</kbd>+<kbd>Pfeiltasten</kbd> · <kbd>Alt</kbd>+<kbd>Umschalt</kbd>+<kbd>Pfeiltasten</kbd> | In einen anderen Bereich wechseln · Größe ändern |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>D</kbd> · <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>W</kbd> | Tab duplizieren · Bereich schließen |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | Leeren · Vollbild |

In `htop`, `btop`, `mc` und `dialog`, die <kbd>F2</kbd> selbst belegen, benennst du per Doppelklick um. Ein Name gilt so lange wie sein Tab.

</details>

<details>
<summary><b>Glas und Symbole per Terminal</b></summary>

Klares Glas und blaue Symbole kannst du auch im Terminal ausprobieren. Das Schema steckt in der Erweiterung, deshalb braucht `gsettings` ihren Ordner.

```sh
dir=~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas
schema=org.gnome.shell.extensions.macos27
gsettings --schemadir "$dir" set "$schema" liquid-glass true  # true, false
gsettings --schemadir "$dir" set "$schema" glass-style clear  # clear, tinted
gsettings --schemadir "$dir" set "$schema" glass-blur 30      # 0–100
gsettings --schemadir "$dir" set "$schema" icon-style tinted  # default, dark, clear, tinted
gsettings --schemadir "$dir" set "$schema" icon-tint blue     # accent, blue, teal, green, yellow, orange, red, pink, purple, slate
```

</details>

<details>
<summary><b>Optionen des Themes</b></summary>

Manche Optionen des [MacTahoe-Themes](https://github.com/vinceliuice/MacTahoe-gtk-theme) schließen sich gegenseitig aus, deshalb entscheidet das Video. Für eine andere Wahl häng sie hinter `-s --` an:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| Option | Ergebnis |
|---|---|
| `--shell -i apple` | Symbol im Knopf „Aktivitäten“: `apple`, `ubuntu`, `tux`, `gnome`, `debian`... |
| `--shell -h bigger` | Höhe der oberen Leiste: `smaller` oder `bigger` |
| `--shell -sf` | Kleinere Schrift in Leiste und Menüs |
| `--shell -ns` | Menüs ohne Schatten |
| `--round` | Maximierte Fenster behalten ihre runden Ecken |
| `--darker` | Noch dunklere dunkle Varianten |
| `-f` | Feste Akzentfarbe |
| `-HD` | Größen für hochauflösende Bildschirme |

</details>

### Dein Telefon

1. Installiere KDE Connect auf dem Telefon, verbinde es mit demselben Netzwerk wie den Rechner und öffne die App.
2. Wähle diesen Rechner und tippe auf *Request pairing*.
3. Bestätige am Rechner, nachdem du geprüft hast, dass beide denselben Schlüssel zeigen.

Alles, was du kopierst, wird geteilt, auch Passwörter. Wenn du das nicht willst, schalte die Zwischenablage in den Einstellungen von GSConnect ab, in den Schnelleinstellungen der oberen Leiste. War KDE Connect schon auf dem Rechner, bleibt es, und dies hier wird nicht installiert.

## Aktualisieren

Diese Zeile holt das neueste Theme, die Symbole und Erweiterungen und alles Neue in Trasluz:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

Gibt es eine neue Version, bietet eine Benachrichtigung an, sie auszuführen. Der Desktop schaut höchstens einmal am Tag in einer öffentlichen Datei dieses Repositorys nach und sendet nichts über dich. So schaltest du die Benachrichtigung ab:

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

Deine Änderungen bleiben: Einstellungen, Farben, Dock, Tastenkürzel, Vorlagen und Erweiterungen, die du abgeschaltet oder entfernt hast, deine Theme-Optionen und deine Firefox-Einstellungen. Ein entferntes Chrome wird nicht neu installiert, und dein Standardbrowser bleibt. Hast du Trasluz installiert, bevor Chrome dazugehörte, ergänzt die Aktualisierung es nicht: Führe die Installationszeile aus, die alles wie am ersten Tag einrichtet.

### Umstieg von Bisel

Bisel heißt jetzt Trasluz. Führe die Aktualisierungszeile von oben aus: Sie macht aus deinem Ordner `~/.bisel` den Ordner `~/.trasluz` und gibt allem, was Bisel hinterlassen hat (Erweiterungen, Notes, Photos und dein Dock), die neuen Namen, damit Aktualisieren und Zurücksetzen es weiterhin finden. Nichts geht verloren.

Gibt es schon beide Ordner, sagt das Skript das und fasst keinen davon an: Führe sie selbst zusammen.

## Kompatibilität

Das Projekt bringt Tests mit, die diese Versionen von Ubuntu und Debian in einem sauberen Container installieren, eine echte GNOME Shell starten und die Erweiterungen prüfen; sie laufen bei Pull Requests und lassen sich von Hand in [GitHub Actions](.github/workflows/test.yml) starten. Anmelde- und Sperrbildschirm sowie der Desktop von Debian laufen in [virtuellen Maschinen](.github/workflows/iso-vm.yml). Die Links laden direkt das offizielle Abbild (64-Bit-PC) herunter:

| System | GNOME | Ergebnis | Download |
|---|---|---|---|
| Arch Linux | 51 | Alles | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | Ohne Schreibtisch-Widgets, abgerundete Ecken in allen Anwendungen, Uhr rechts, Systemmenü, Anwendungsmenüs, Mission Control, Lautstärke in der Ecke und eigenen Sperrbildschirm. Die Screenshot-Leiste ist die von GNOME, die Zwischenablage behält nur Text, den du mit <kbd>Strg</kbd>+<kbd>V</kbd> einfügst, und das Mausrad scrollt nur in Browsern | [ISO, 4,8 GB](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | Alles außer den Anwendungsmenüs und, in Dateien, dem Senden ans Telefon | [ISO, 6,3 GB](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | Alles. Canonical aktualisiert diese Version nicht mehr | [ISO, 5,7 GB](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | Alles | [ISO, 6,5 GB](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | Alles | [ISO, 6,6 GB](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | Alles | [ISO, 0,8 GB](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

Debian ist am schlanksten: Sein offizielles Abbild lädt den Rest während der Installation. Lass im Installationsprogramm das Root-Passwort leer, damit dein Benutzer `sudo` verwenden kann, wähle GNOME und führe vor der Zeile oben `sudo apt install curl` aus.

Benötigt wird der GNOME-Desktop. Unter Kubuntu, Xubuntu oder Ubuntu Server bricht das Skript ab, ohne etwas zu ändern.

Die Menüs einer Anwendung entstehen aus ihren Tastenkürzeln. Unter Ubuntu 22.04 und 24.04 und unter Debian 13 wechselt eine bereits geöffnete Anwendung erst zwischen Hell und Dunkel, wenn du sie schließt und neu öffnest.

## Zurücksetzen

Bevor eine Einstellung geändert wird, speichert das Skript alle in `~/.trasluz/system/backup-<Datum>`, dazu deinen GTK-4-Ordner, deine Flatpak-Berechtigungen und die `user.js` und den Ordner `chrome` jedes Firefox-Profils. Um die älteste Sicherung wiederherzustellen, also den Stand vor der ersten Installation, schließe Firefox und führe aus:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Alles, was Trasluz in deinem persönlichen Ordner ergänzt, liegt in einem versteckten Ordner, `~/.trasluz`; wo GNOME es anderswo braucht, liegt eine Verknüpfung. Dateien, die nur an ihrem Platz funktionieren, bleiben dort: Browserprofile, Flatpak-Berechtigungen, deine Dokumentvorlagen, die Schriften und, wenn Snaps installiert sind, die Symbole. Beim Zurücksetzen verschwinden der Ordner und seine Verknüpfungen. Deine Notizen, deine Originalfotos und die gesicherten Einstellungen wandern nach `~/.local/share`.

Dein früherer Standardbrowser, Texteditor und Bildbetrachter kommen zurück; Chrome mit seinen Daten und VLC bleiben installiert.

Auch der Anmeldebildschirm von Arch, Ubuntu oder Debian wird wiederhergestellt und Notes entfernt, nicht aber, was du darin geschrieben hast, die noch leeren Vorlagen und die Ports, die in der Firewall für das Telefon geöffnet wurden. Melde dich danach ab und wieder an. Erweiterungen, Themes, Symbole und Pakete bleiben ungenutzt auf der Festplatte.

Der Anmeldebildschirm gilt für den ganzen Rechner, also sehen ihn auch die anderen Benutzer. Unter Ubuntu 22.04 und 24.04 teilt er sich den Stil mit dem Desktop, deshalb ändern sich auch deren obere Leiste und Menüs. Aktualisiert Ubuntu sein eigenes Theme, sieht der Bildschirm wieder normal aus: Führe die Aktualisierungszeile aus, um ihn neu zu gestalten.

Unter Debian 13 bleibt er nach einer Aktualisierung gestaltet. Wird GNOME selbst aktualisiert, führe die Aktualisierungszeile aus, um den Bildschirm aus den neuen Dateien neu zu bauen.

Unter Arch wird keine Datei von GNOME verändert: Der Stil liegt nur auf diesem Bildschirm darüber und entsteht nach jeder Aktualisierung der GNOME Shell von selbst neu.

### Das ganze System

Startet der Desktop nicht oder sollen auch die Pakete wieder wie vorher sein, kehre zur Sicherung von vor der ersten Installation zurück. Deine Dateien in `/home` bleiben, wie sie jetzt sind. Führe in einem Terminal oder in der Textkonsole, die <kbd>Strg</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd> öffnet, aus:

```sh
sudo timeshift --restore
```

Wähle die Sicherung namens „Before Golden Gate“ und übernimm die vorgeschlagenen Optionen. Um die Sicherungen zu löschen und Platz freizugeben: `sudo timeshift --delete-all`.

## Aus dem Quellcode bauen

Um Trasluz zu installieren, brauchst du das nicht: Das Installationsprogramm lädt die Programme fertig kompiliert herunter. Notes, Photos, das Scrollen und die Bausteine für Dateien und Einstellungen sind in Rust geschrieben, der Rest ist JavaScript für die GNOME Shell, CSS und Bash.

Unter Ubuntu 22.04 oder neuer, mit der [Rust-Toolchain](https://rustup.rs/):

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

Die Programme liegen in `target/release/`. Der vollständige Build, wie er für die Releases läuft, ist [`test/build.sh`](test/build.sh).

## Hinweise

- Es ist eine Nachbildung, nicht macOS. Menüs, Fenster und Anwendungen sind weiterhin die von GNOME.
- Google Chrome braucht amd64. Unter Arch kommt es aus dem AUR.
- Notes, Photos und ihre Einträge in Dateien gibt es auf Englisch, Spanisch und Chinesisch.
- Die Bilder stammen aus den automatischen Tests. Auf echter Hardware wurde nicht getestet.

## Mitmachen

Sieht auf deinem Desktop etwas falsch aus? [Eröffne ein Issue](https://github.com/eyverode/trasluz/issues) und nenne dein System, deine GNOME-Version und häng ein Bild an. Pull Requests sind willkommen. Wie das geht, steht in [Contributing](CONTRIBUTING.md) (auf Englisch). Eine Sicherheitslücke meldest du nach der [Sicherheitsrichtlinie](SECURITY.md): vertraulich, nie in einem Issue.

## Lizenz

Trasluz steht unter der [MIT](LICENSE)-Lizenz. Die Änderungen für GNOME 51 in [`ports/`](ports/gnome-51) behalten die [GPL-3.0](ports/LICENSE) ihrer Erweiterungen, und die Lizenzen der übrigen Bestandteile stehen in [NOTICE.txt](NOTICE.txt).

## Danksagungen

Das Aussehen ist das Werk anderer und wird beim Ausführen des Skripts von deren eigenen Seiten heruntergeladen: [GWfox-T](https://github.com/akkva/GWfox-T) von akkva für Firefox (MPL-2.0, mit [unserer Ergänzung für Linux](firefox/linux.css)), die von Juwan-Hwang gesammelten [macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors) (die Zeichnungen stammen von Apple), [MacTahoe-Theme](https://github.com/vinceliuice/MacTahoe-gtk-theme) und [Symbole](https://github.com/vinceliuice/MacTahoe-icon-theme) von vinceliuice, die Symbole von macOS 27, gesammelt von [ljmng7](https://github.com/ljmng7/macOS27-system-icons) (deren Ebenen, aus denen dein Rechner die dunklen zeichnet) und [zagnut531](https://github.com/zagnut531/macOS-27-Icons) (die hellen), die Zeichnungen stammen von Apple, der Ordner aus [folderify](https://github.com/lgarron/folderify) von lgarron, [Dash2Dock Animated](https://github.com/icedman/dash2dock-lite) und [Search Light](https://github.com/icedman/search-light) von icedman, mit [Änderungen für GNOME 51](ports/gnome-51) von nilaymallikk, smolpupperino, juanresendiz813 und HackerShohag, unter der [GPL-3.0](ports/LICENSE) wie beide Erweiterungen, [Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab) von dsheeler, [Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/) und [Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/) von Arnis K, [Global Menu](https://github.com/Unmade760/orbit-global-menu) von Unmade, [Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator) von Tudmotu, [Tiling Shell](https://github.com/domferr/tilingshell) von domferr, [Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners) von flexagoon, [GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect) von Andy Holmes, [Timeshift](https://github.com/linuxmint/timeshift) von Linux Mint, die Oberfläche von Notes aus [NotesCTL](https://github.com/viticci/notesctl) sowie die Autoren aller Erweiterungen. Die Update-Benachrichtigung, die an den Hintergrund angepasste Leiste und die Idee zu Iridescence gehen auf [macOS Golden Gate für KDE](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde) von lestercorderomurillo zurück; weder Code noch Grafiken wurden übernommen. San Francisco ist die Schrift von Apple mit eigener Lizenz; dieses Repository enthält sie nicht. Keine Verbindung zu Apple oder Canonical.

Google Chrome ist Software von Google und unterliegt eigenen Bedingungen.

macOS ist eine Marke von Apple Inc. Dieses Projekt ist weder mit Apple verbunden noch von Apple unterstützt.

## Sterne-Verlauf

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="Sterne-Verlauf" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
