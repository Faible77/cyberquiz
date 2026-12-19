//! Hilfsfunktionen nur für Tests: kleine Fragen und Lernstände bauen.

use crate::frage::{Aufgabe, Frage};
use crate::kasten::Eintrag;
use crate::lernstand::Lernstand;

pub fn frage(id: &str, stufe: u8) -> Frage {
    Frage {
        id: id.into(),
        stufe,
        thema: "Test".into(),
        text: "?".into(),
        aufgabe: Aufgabe::Zahl { loesung: 1, einheit: None },
        erklaerung: "e".into(),
        demo: None,
    }
}

/// `n` Fragen der Stufe `stufe` mit ids "<praefix>0", "<praefix>1", …
pub fn fragen(praefix: &str, stufe: u8, n: usize) -> Vec<Frage> {
    (0..n).map(|i| frage(&format!("{praefix}{i}"), stufe)).collect()
}

pub fn setze(stand: &mut Lernstand, id: &str, fach: u8, faellig: u32) {
    stand.eintraege.insert(id.into(), Eintrag { fach, faellig });
}
