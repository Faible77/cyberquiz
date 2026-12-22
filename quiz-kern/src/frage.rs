//! Eine einzelne Quizfrage und die Prüfung, ob eine Antwort stimmt.

use crate::rechnen::Art;
use crate::raster::{Grad, Thema};

/// Was bei einer Frage zu tun ist. Ein `enum` ist in Rust ein Typ mit
/// mehreren Varianten, und jede Variante darf eigene Daten tragen.
/// So kann eine Zahl-Frage keine `optionen` haben: Der Compiler verhindert es.
#[derive(Debug, Clone, PartialEq)]
pub enum Aufgabe {
    /// Eine von mehreren Antworten antippen. `richtig` ist der Index in `optionen`.
    Auswahl { optionen: Vec<String>, richtig: usize },
    /// Paare verbinden. Gespeichert ist die richtige Zuordnung: links ↔ rechts.
    Zuordnen { paare: Vec<(String, String)> },
    /// Eine ganze Zahl eintippen.
    Zahl { loesung: i64, einheit: Option<String> },
    /// Eine Vorlage für eine Rechenfrage. Sie hat noch keine Zahlen: Erst
    /// `rechnen::konkretisiere` macht daraus mit einem Startwert eine gewöhnliche
    /// Zahl-Frage. Darum gibt es dafür keine Antwort zu prüfen.
    Rechnen { art: Art },
}

/// Eine Quizfrage. `Option<String>` heißt: Es gibt einen Text oder keinen (`None`).
/// Rust kennt kein `null`, fehlende Werte müssen so ausdrücklich erlaubt werden.
#[derive(Debug, Clone, PartialEq)]
pub struct Frage {
    pub id: String,
    /// In welchem Feld des Rasters die Frage liegt: Thema und Schwierigkeitsgrad.
    pub thema: Thema,
    pub grad: Grad,
    pub text: String,
    pub aufgabe: Aufgabe,
    pub erklaerung: String,
    /// Verweis auf eine interaktive Darstellung in der Werkstatt, z. B. "bit-schalter".
    pub demo: Option<String>,
}

/// Die gegebene Antwort, immer bezogen auf die Originalreihenfolge in der Datei.
#[derive(Debug, Clone, PartialEq)]
pub enum Antwort {
    /// Index der gewählten Option.
    Auswahl(usize),
    /// `v[i] = j` heißt: Links-Eintrag `i` wurde dem Rechts-Eintrag `j` zugeordnet.
    Zuordnen(Vec<usize>),
    Zahl(i64),
}

/// Prüft eine Antwort. `&Frage` ist eine *Leihgabe* (Borrow): Die Funktion darf
/// die Frage lesen, besitzt sie aber nicht. Der Aufrufer behält sie.
pub fn ist_richtig(frage: &Frage, antwort: &Antwort) -> bool {
    // `match` über ein Paar: Jede Kombination aus Aufgabe und Antwort wird behandelt.
    match (&frage.aufgabe, antwort) {
        (Aufgabe::Auswahl { richtig, .. }, Antwort::Auswahl(gewaehlt)) => gewaehlt == richtig,
        (Aufgabe::Zuordnen { paare }, Antwort::Zuordnen(zuordnung)) => {
            // Richtig ist nur, wenn jeder Links-Eintrag i auf genau seinen Partner i zeigt.
            zuordnung.len() == paare.len()
                && zuordnung.iter().enumerate().all(|(links, rechts)| links == *rechts)
        }
        (Aufgabe::Zahl { loesung, .. }, Antwort::Zahl(eingabe)) => eingabe == loesung,
        // Eine Vorlage wird nie direkt beantwortet, geprüft wird die konkretisierte Frage.
        (Aufgabe::Rechnen { .. }, _) => false,
        // Jede andere Kombination (z. B. Zahl-Antwort auf Auswahl-Frage) ist falsch.
        _ => false,
    }
}

/// Liest eine eingetippte Zahl und toleriert Leerzeichen und Tausenderpunkte.
/// Ein Punkt gilt nur als Tausendertrenner, wenn jede Gruppe nach der ersten genau
/// 3 Ziffern hat (`1.024`, `12.345.678`). Sonst, und bei jedem Komma, ist es keine
/// ganze Zahl: `1.5`, `2.0` und `1,5` ergeben `None`. Dann gilt das noch nicht als Antwort.
pub fn parse_zahl(eingabe: &str) -> Option<i64> {
    let ohne_leer: String = eingabe
        .chars()
        .filter(|zeichen| !matches!(zeichen, ' ' | '\u{202F}' | '\u{00A0}'))
        .collect();
    if ohne_leer.contains(',') {
        return None;
    }
    let mut gruppen = ohne_leer.split('.');
    // `split` liefert immer mindestens ein Stück.
    let erste = gruppen.next()?;
    let mut bereinigt = String::from(erste);
    let ziffern = erste.strip_prefix('-').unwrap_or(erste);
    // Kommt nach der ersten Gruppe noch ein Punkt, muss die erste Gruppe 1 bis 3 Ziffern
    // haben und darf nicht mit 0 beginnen (sonst waere `0.024` eine Dezimalzahl).
    let hat_punkt = ohne_leer.contains('.');
    if hat_punkt
        && (ziffern.is_empty()
            || ziffern.len() > 3
            || ziffern.starts_with('0')
            || !ziffern.chars().all(|zeichen| zeichen.is_ascii_digit()))
    {
        return None;
    }
    for gruppe in gruppen {
        if gruppe.len() != 3 || !gruppe.chars().all(|zeichen| zeichen.is_ascii_digit()) {
            return None;
        }
        bereinigt.push_str(gruppe);
    }
    // `.ok()` macht aus einem `Result` (Erfolg oder Fehler) eine `Option` (Wert oder nichts).
    bereinigt.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frage_mit(aufgabe: Aufgabe) -> Frage {
        Frage {
            id: "test".into(),
            thema: Thema::Computer,
            grad: Grad::Basic,
            text: "Testfrage?".into(),
            aufgabe,
            erklaerung: "Weil.".into(),
            demo: None,
        }
    }

    fn auswahl() -> Frage {
        frage_mit(Aufgabe::Auswahl {
            optionen: vec!["a".into(), "b".into(), "c".into(), "d".into()],
            richtig: 0,
        })
    }

    #[test]
    fn auswahl_richtig_und_falsch() {
        assert!(ist_richtig(&auswahl(), &Antwort::Auswahl(0)));
        assert!(!ist_richtig(&auswahl(), &Antwort::Auswahl(2)));
    }

    #[test]
    fn zuordnen_nur_ganz_richtig() {
        let f = frage_mit(Aufgabe::Zuordnen {
            paare: vec![
                ("22".into(), "SSH".into()),
                ("443".into(), "HTTPS".into()),
                ("53".into(), "DNS".into()),
            ],
        });
        assert!(ist_richtig(&f, &Antwort::Zuordnen(vec![0, 1, 2])));
        assert!(!ist_richtig(&f, &Antwort::Zuordnen(vec![1, 0, 2])));
        assert!(!ist_richtig(&f, &Antwort::Zuordnen(vec![0, 1])));
    }

    #[test]
    fn zahl_vergleich() {
        let f = frage_mit(Aufgabe::Zahl { loesung: 256, einheit: None });
        assert!(ist_richtig(&f, &Antwort::Zahl(256)));
        assert!(!ist_richtig(&f, &Antwort::Zahl(255)));
    }

    #[test]
    fn vorlage_ist_nie_richtig() {
        let f = frage_mit(Aufgabe::Rechnen { art: Art::BinaerZuDezimal { bits: 4 } });
        assert!(!ist_richtig(&f, &Antwort::Zahl(0)));
    }

    #[test]
    fn antwort_falscher_typ_ist_falsch() {
        assert!(!ist_richtig(&auswahl(), &Antwort::Zahl(0)));
    }

    #[test]
    fn parse_zahl_toleriert_schreibweisen() {
        assert_eq!(parse_zahl(" 1.024 "), Some(1024));
        assert_eq!(parse_zahl("1 024"), Some(1024));
        assert_eq!(parse_zahl("1024"), Some(1024));
        assert_eq!(parse_zahl("1\u{202F}024"), Some(1024));
        assert_eq!(parse_zahl("-3"), Some(-3));
        assert_eq!(parse_zahl(""), None);
        assert_eq!(parse_zahl("   "), None);
        assert_eq!(parse_zahl("abc"), None);
        assert_eq!(parse_zahl("12a"), None);
        assert_eq!(parse_zahl("1.5"), None);
        assert_eq!(parse_zahl("1,5"), None);
        assert_eq!(parse_zahl("2.0"), None);
        assert_eq!(parse_zahl("12.345.678"), Some(12345678));
        assert_eq!(parse_zahl("1.024"), Some(1024));
        assert_eq!(parse_zahl(".024"), None);
        assert_eq!(parse_zahl("0.024"), None);
        assert_eq!(parse_zahl("-0.5"), None);
        assert_eq!(parse_zahl("1234.567"), None);
        assert_eq!(parse_zahl("-1.024"), Some(-1024));
        assert_eq!(parse_zahl("1..024"), None);
        assert_eq!(parse_zahl("1."), None);
        assert_eq!(parse_zahl("1.0245"), None);
        assert_eq!(parse_zahl("1\u{00A0}024"), Some(1024));
    }
}
