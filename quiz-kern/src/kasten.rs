//! Der Lernkarteikasten (Leitner-System): 5 Fächer, je höher, desto seltener kommt eine Frage.

use serde::{Deserialize, Serialize};

/// Nach wie vielen Tagen eine Frage wieder dran ist, je nach Fach.
/// Fach 1 → 1 Tag, Fach 2 → 3 Tage, … Fach 5 → 30 Tage.
pub const INTERVALLE: [u32; 5] = [1, 3, 7, 14, 30];

/// Fach für eine neue Frage, die gleich beim ersten Mal richtig war: Wer die Antwort
/// schon kennt, sieht die Frage erst nach 7 Tagen wieder.
pub const FACH_SOFORT_RICHTIG: u8 = 3;

/// Wo eine Frage im Kasten liegt und ab welchem Tag sie wieder dran ist.
/// `faellig` ist eine Tagesnummer (Tage seit 1970), keine Uhrzeit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Eintrag {
    pub fach: u8,
    pub faellig: u32,
}

/// Berechnet, in welches Fach eine Frage nach einer Antwort kommt.
///
/// Die Regel in Worten:
/// - Antwort **falsch** → immer Fach 1, egal wo die Frage vorher war.
/// - Antwort **richtig** → ein Fach höher. Eine neue Frage (`bisher` ist `None`)
///   überspringt die ersten Fächer und landet in Fach 3. Höher als Fach 5 geht es nicht.
pub fn neues_fach(bisher: Option<u8>, richtig: bool) -> u8 {
    // `match` prüft die Muster von oben nach unten, das erste passende gewinnt.
    match (bisher, richtig) {
        // Falsch: Das `_` heißt „egal, in welchem Fach sie vorher war“.
        (_, false) => 1,
        // Neue Frage, richtig beantwortet: Sie überspringt die kurzen Abstände.
        (None, true) => FACH_SOFORT_RICHTIG,
        // Bekannte Frage, richtig: ein Fach höher, aber nie über 5.
        (Some(fach), true) => (fach + 1).min(5),
    }
}

/// Wertet eine Antwort aus: neues Fach und neuer Fälligkeitstag.
pub fn bewerte(bisher: Option<&Eintrag>, richtig: bool, heute: u32) -> Eintrag {
    // `.map(|e| e.fach)` holt aus `Some(eintrag)` das Fach. Aus `None` bleibt `None`.
    let fach = neues_fach(bisher.map(|eintrag| eintrag.fach), richtig);
    // Fächer zählen ab 1, die Liste ab 0, daher `fach - 1`.
    let tage = INTERVALLE[usize::from(fach) - 1];
    Eintrag { fach, faellig: heute + tage }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neues_fach_regel() {
        assert_eq!(neues_fach(None, true), 3, "neue Frage richtig → Fach 3");
        assert_eq!(neues_fach(Some(1), true), 2, "Fach 1 richtig → Fach 2");
        assert_eq!(neues_fach(Some(5), true), 5, "Fach 5 ist das oberste");
        assert_eq!(neues_fach(Some(4), false), 1, "falsch → zurück in Fach 1");
        assert_eq!(neues_fach(None, false), 1, "neue Frage falsch → Fach 1");
    }

    #[test]
    fn bewerte_setzt_faelligkeit() {
        assert_eq!(bewerte(None, true, 100), Eintrag { fach: 3, faellig: 107 });
        assert_eq!(bewerte(None, false, 100), Eintrag { fach: 1, faellig: 101 });
        let fach2 = Eintrag { fach: 2, faellig: 100 };
        assert_eq!(bewerte(Some(&fach2), true, 100), Eintrag { fach: 3, faellig: 107 });
        let fach4 = Eintrag { fach: 4, faellig: 100 };
        assert_eq!(bewerte(Some(&fach4), false, 100), Eintrag { fach: 1, faellig: 101 });
    }
}
