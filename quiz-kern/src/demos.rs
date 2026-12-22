//! Die Darstellungen der Werkstatt. Hier steht die Liste an genau einer Stelle:
//! Die Oberfläche zeigt sie an, die Prüfung der Fragen nimmt die ids daraus.

pub struct Demo {
    pub id: &'static str,
    pub titel: &'static str,
    pub beschreibung: &'static str,
}

pub const DEMOS: [Demo; 2] = [
    Demo {
        id: "bit-schalter",
        titel: "Bit-Schalter",
        beschreibung: "Acht Schalter umlegen und sehen, welche Zahl und welches Zeichen daraus wird.",
    },
    Demo {
        id: "passwort-rechner",
        titel: "Passwort-Rechner",
        beschreibung: "Länge und Zeichenvorrat ändern und sehen, wie lange Raten dauert.",
    },
];

/// Nur die ids, in der Form, die `pruefe_fragen` erwartet.
pub fn demo_ids() -> Vec<&'static str> {
    DEMOS.iter().map(|demo| demo.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn demo_ids_eindeutig() {
        let ids: HashSet<&str> = DEMOS.iter().map(|demo| demo.id).collect();
        assert_eq!(ids.len(), DEMOS.len());
    }
}
