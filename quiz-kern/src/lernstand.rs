//! Der Lernstand: für jede Frage das Fach und wann sie wieder dran ist.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::kasten::{Eintrag, bewerte};

/// Die Format-Version des gespeicherten JSON. Ändert sich das Format später,
/// erkennt die App alte Stände an dieser Nummer.
const VERSION: u32 = 1;

/// Der gesamte Lernstand. `BTreeMap` ist ein sortiertes Wörterbuch:
/// Frage-id → Eintrag. Sortiert, damit der Export immer gleich aussieht.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lernstand {
    pub version: u32,
    pub eintraege: BTreeMap<String, Eintrag>,
}

impl Lernstand {
    /// Ein frischer, leerer Stand.
    pub fn leer() -> Self {
        Lernstand { version: VERSION, eintraege: BTreeMap::new() }
    }

    /// Als JSON-Text, zum Speichern und Exportieren.
    pub fn zu_json(&self) -> String {
        // `expect` statt `?`: Dieses Serialisieren kann bei unseren Typen nicht scheitern.
        serde_json::to_string(self).expect("Lernstand ist immer als JSON darstellbar")
    }

    /// Aus JSON-Text. Bei kaputtem Text oder unbekannter Version gibt es einen Fehler,
    /// und der Aufrufer behält seinen alten Stand.
    pub fn aus_json(text: &str) -> Result<Lernstand, String> {
        let mut stand: Lernstand =
            serde_json::from_str(text).map_err(|fehler| format!("Kein gültiger Lernstand: {fehler}"))?;
        if stand.version > VERSION {
            return Err(format!(
                "Dieser Lernstand braucht eine neuere Version der App (Format {}).",
                stand.version
            ));
        }
        if stand.version < VERSION {
            return Err(format!("Unbekannte Lernstand-Version {}.", stand.version));
        }
        // Von Hand veränderte Werte reparieren: Fach muss zwischen 1 und 5 liegen.
        // `values_mut` leiht jeden Eintrag *veränderbar* aus (`&mut`).
        for eintrag in stand.eintraege.values_mut() {
            eintrag.fach = eintrag.fach.clamp(1, 5);
        }
        Ok(stand)
    }

    /// Trägt eine Antwort ein. `&mut self` heißt: Diese Methode verändert den Stand.
    pub fn eintragen(&mut self, frage_id: &str, richtig: bool, heute: u32) {
        let neu = bewerte(self.eintraege.get(frage_id), richtig, heute);
        self.eintraege.insert(frage_id.to_string(), neu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kasten::Eintrag;

    fn beispiel() -> Lernstand {
        let mut stand = Lernstand::leer();
        stand.eintraege.insert("a".into(), Eintrag { fach: 2, faellig: 20 });
        stand.eintraege.insert("b".into(), Eintrag { fach: 5, faellig: 90 });
        stand
    }

    #[test]
    fn json_hin_und_zurueck() {
        let stand = beispiel();
        assert_eq!(Lernstand::aus_json(&stand.zu_json()).unwrap(), stand);
    }

    #[test]
    fn json_kaputt() {
        assert!(Lernstand::aus_json("{").is_err());
        assert!(Lernstand::aus_json("").is_err());
        let fehler = Lernstand::aus_json(r#"{"version":2,"eintraege":{}}"#).unwrap_err();
        assert!(fehler.contains("neuere Version"), "{fehler}");
    }

    #[test]
    fn json_fach_wird_geklemmt() {
        let text = r#"{"version":1,"eintraege":{"a":{"fach":0,"faellig":5},"b":{"fach":9,"faellig":5}}}"#;
        let stand = Lernstand::aus_json(text).unwrap();
        assert_eq!(stand.eintraege["a"].fach, 1);
        assert_eq!(stand.eintraege["b"].fach, 5);
    }

    #[test]
    fn eintragen_nutzt_den_karteikasten() {
        let mut stand = beispiel();
        stand.eintragen("a", true, 30);
        assert_eq!(stand.eintraege["a"], Eintrag { fach: 3, faellig: 37 });
        stand.eintragen("neu", false, 30);
        assert_eq!(stand.eintraege["neu"], Eintrag { fach: 1, faellig: 31 });
    }
}
