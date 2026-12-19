//! Druckt alle Fragen als Markdown-Liste, zum Durchlesen und Prüfen.
//! Aufruf: `cargo run -p quiz-kern --example fragenliste > liste.md`

use quiz_kern::frage::Aufgabe;
use quiz_kern::fragen::alle_fragen;

fn main() {
    let mut letzte_stufe = 0;
    for frage in alle_fragen() {
        if frage.stufe != letzte_stufe {
            println!("\n## Stufe {}\n", frage.stufe);
            letzte_stufe = frage.stufe;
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
        }
        println!("\n*Thema:* {} · *Erklärung:* {}", frage.thema, frage.erklaerung);
        if let Some(demo) = &frage.demo {
            println!(" · *Ausprobieren:* {demo}");
        }
        println!();
    }
}
