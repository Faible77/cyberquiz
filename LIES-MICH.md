# Cyberquiz

Lern-App zu Computer, Netzwerk und Sicherheit, in Rust geschrieben. Sie läuft im Browser als WebAssembly und lässt sich auf dem Handy wie eine App auf den Startbildschirm legen. Nach dem ersten Laden funktioniert sie offline. Der Lernstand bleibt im Browser des Geräts.

## Ordner

| Ordner | Inhalt |
|---|---|
| `quiz-kern/` | die ganze Logik ohne Browser: Fragen, Karteikasten, Runde, Freischaltung, Rechnungen |
| `quiz-kern/fragen/` | die Fragen, eine TOML-Datei pro Stufe |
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

In `quiz-kern/fragen/stufe-<n>.toml` einen Block anhängen. Die `id` muss eindeutig sein. `richtig` zählt ab 0. Die App mischt die Reihenfolge selbst.

```toml
[[frage]]
id = "s1-meine-frage"
thema = "Computer"
typ = "auswahl"
text = "Die Frage?"
optionen = ["richtig", "falsch 1", "falsch 2", "falsch 3"]
richtig = 0
erklaerung = "Warum das so ist."

[[frage]]
id = "s1-meine-paare"
thema = "Netzwerk"
typ = "zuordnen"
text = "Ordne zu."
paare = [["links 1", "rechts 1"], ["links 2", "rechts 2"], ["links 3", "rechts 3"]]
erklaerung = "…"

[[frage]]
id = "s1-meine-zahl"
thema = "Computer"
typ = "zahl"
text = "Wie viel ist …?"
loesung = 42
einheit = "Stück"   # optional
erklaerung = "…"
```

Optional verweist `demo = "bit-schalter"` oder `demo = "passwort-rechner"` auf die Werkstatt.

Danach `cargo test -p quiz-kern` ausführen. Der Test `alle_fragen_sind_gueltig` meldet Fehler mit der `id`. Zum Durchlesen erzeugt `cargo run -p quiz-kern --example fragenliste` die Fragenliste.

## Veröffentlichen

Ein Push auf `main` reicht. GitHub testet, baut und stellt die App auf GitHub Pages. Den Ablauf siehst du im Repo unter „Actions“. Auf dem Handy kommt die neue Version beim übernächsten Öffnen an, sobald es online war.
