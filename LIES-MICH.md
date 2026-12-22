# Cyberquiz

Lern-App zu Computer, Netzwerk, Cybersecurity, Kryptografie und Bitcoin Core, in Rust geschrieben. Sie läuft im Browser als WebAssembly und lässt sich auf dem Handy wie eine App auf den Startbildschirm legen. Nach dem ersten Laden funktioniert sie offline. Der Lernstand bleibt im Browser des Geräts.

## Ordner

| Ordner | Inhalt |
|---|---|
| `quiz-kern/` | die ganze Logik ohne Browser: Fragen, Karteikasten, Runde, Freischaltung, Rechnungen |
| `quiz-kern/fragen/` | die Fragen, eine TOML-Datei pro Feld: `<thema>/<grad>.toml` (5 Themen mal Basic, Advanced, Expert) |
| `quiz-web/` | die Oberfläche (Leptos), dazu Service Worker, Manifest und Icons in `public/` |
| `werkzeuge/icon.py` | erzeugt die Icons neu |
| `.github/workflows/pages.yml` | baut und veröffentlicht bei jedem Push auf `main` |

## Lokal starten

```
cd quiz-web
trunk serve
```

Dann http://127.0.0.1:8080 öffnen. Bei jeder gespeicherten Änderung baut trunk neu.

Tests der Logik: `cargo test -p quiz-kern`

## Eine Frage ergänzen

In `quiz-kern/fragen/<thema>/<grad>.toml` einen Block anhängen, zum Beispiel `computer/basic.toml`. Thema und Grad ergeben sich aus dem Dateipfad, ein `thema`-Feld gibt es nicht (die Datei lehnt es ab). Die `id` muss eindeutig sein und lautet `<thema>-<grad>-<kurzname>`. `richtig` zählt ab 0. Die App mischt die Reihenfolge selbst.

```toml
[[frage]]
id = "computer-basic-meine-frage"
typ = "auswahl"
text = "Die Frage?"
optionen = ["richtig", "falsch 1", "falsch 2", "falsch 3"]
richtig = 0
erklaerung = "Warum das so ist."

[[frage]]
id = "computer-basic-meine-paare"
typ = "zuordnen"
text = "Ordne zu."
paare = [["links 1", "rechts 1"], ["links 2", "rechts 2"], ["links 3", "rechts 3"]]
erklaerung = "…"

[[frage]]
id = "computer-basic-meine-zahl"
typ = "zahl"
text = "Wie viel ist …?"
loesung = 42
einheit = "Stück"   # optional
erklaerung = "…"
```

Eine Auswahl-Frage braucht vier verschiedene Optionen, eine Zuordnung drei bis sechs Paare. Optional verweist `demo = "bit-schalter"` oder `demo = "passwort-rechner"` auf die Werkstatt.

Danach `cargo test -p quiz-kern` ausführen. Der Test `alle_fragen_sind_gueltig` meldet Fehler mit der `id`. Zum Durchlesen erzeugt `cargo run -p quiz-kern --example fragenliste` die Fragenliste.

## Rechenfragen

Eine Rechenfrage ist eine Vorlage: Sie hat eine feste `id`, aber keine festen Zahlen. Bei jeder Runde würfelt die App neue Zahlen und schreibt Text, Lösung und Erklärung selbst. `text` und `erklaerung` dürfen bei `typ = "rechnen"` **nicht** in der Datei stehen. Optional gibt es `hinweis = "…"`: ein fester Satz, der hinter die erzeugte Erklärung kommt (für die Lehre, die die Rechnung allein nicht sagt). `hinweis` gibt es nur bei `rechnen`. Ein Feld, das nicht zur Art gehört, ist ein Fehler.

```toml
[[frage]]
id = "computer-basic-binaer-8"
typ = "rechnen"
art = "binaer-zu-dezimal"
bits = 8
demo = "bit-schalter"   # optional
```

| `art` | Felder (erlaubter Spielraum) | Beispielfrage |
|---|---|---|
| `binaer-zu-dezimal` | `bits` (2 bis 16) | Welche Dezimalzahl ergibt die Binärzahl 1011 0010? |
| `hex-zu-dezimal` | `stellen` (1 bis 4) | Welche Dezimalzahl ergibt 0x2F? |
| `subnetz-geraete` | `praefix_von`, `praefix_bis` (8 ≤ von ≤ bis ≤ 30) | Wie viele Geräte-Adressen hat ein /24-Netz? |
| `subnetz-anzahl` | `praefix_von`, `praefix_bis` (8 ≤ von ≤ bis ≤ 29) | Wie viele /26-Netze passen in ein /24-Netz? |
| `moeglichkeiten` | `vorrat` (2, 10 oder 26), `laenge_von`, `laenge_bis` (1 ≤ von ≤ bis; `vorrat`^`laenge_bis` muss in eine 64-Bit-Zahl passen, bei 26 also höchstens 13) | Wie viele PINs mit 4 Stellen gibt es? (2 = Bit, 10 = Ziffern, 26 = Kleinbuchstaben) |

`cargo run -p quiz-kern --example fragenliste` zeigt bei jeder Vorlage ein Beispiel mit Startwert 1.

## Veröffentlichen

Ein Push auf `main` reicht. GitHub testet, baut und stellt die App auf GitHub Pages. Den Ablauf siehst du im Repo unter „Actions“. Auf dem Handy kommt die neue Version beim übernächsten Öffnen an, sobald es online war.
