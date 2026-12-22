//! Druckt alle Fragen als Markdown-Liste, zum Durchlesen und Prüfen.
//! Aufruf: `cargo run -p quiz-kern --example fragenliste > liste.md`

use quiz_kern::frage::Aufgabe;
use quiz_kern::fragen::alle_fragen;
use quiz_kern::rechnen::konkretisiere;

fn main() {
    // `alle_fragen` liefert die Fragen Feld für Feld. Eine Überschrift kommt immer dann,
    // wenn das Feld wechselt. Leere Felder haben keine Fragen und tauchen deshalb nicht auf.
    let mut letztes_feld = None;
    for frage in alle_fragen() {
        if letztes_feld != Some((frage.thema, frage.grad)) {
            println!("\n## {} · {}\n", frage.thema.titel(), frage.grad.titel());
            letztes_feld = Some((frage.thema, frage.grad));
        }
        println!("### {} ({})\n", frage.text, frage.id);
        match &frage.aufgabe {
            Aufgabe::Auswahl { optionen, richtig } => {
                for (i, option) in optionen.iter().enumerate() {
                    let marke = if i == *richtig { "**✓**" } else { "–" };
                    println!("- {marke} {option}");
                }
            }
            Aufgabe::Zuordnen { paare } => {
                for (links, rechts) in paare {
                    println!("- {links} ↔ {rechts}");
                }
            }
            Aufgabe::Zahl { loesung, einheit } => {
                println!("- Lösung: **{loesung}** {}", einheit.as_deref().unwrap_or(""));
            }
            Aufgabe::Rechnen { .. } => {
                // Eine Vorlage hat keine festen Zahlen. Zur Ansicht kommt ein Beispiel mit Startwert 1.
                let beispiel = konkretisiere(&frage, 1);
                println!("- Vorlage, Beispiel mit Startwert 1:");
                println!("  - Frage: {}", beispiel.text);
                if let Aufgabe::Zahl { loesung, einheit } = &beispiel.aufgabe {
                    println!("  - Lösung: **{loesung}** {}", einheit.as_deref().unwrap_or(""));
                }
                println!("\n*Erklärung (Beispiel):* {}", beispiel.erklaerung);
            }
        }
        if !matches!(frage.aufgabe, Aufgabe::Rechnen { .. }) {
            println!("\n*Erklärung:* {}", frage.erklaerung);
        }
        if let Some(demo) = &frage.demo {
            println!(" · *Ausprobieren:* {demo}");
        }
        println!();
    }
}
