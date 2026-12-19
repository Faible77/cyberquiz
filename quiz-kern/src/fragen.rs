//! Fragen aus TOML-Dateien laden und auf Fehler prüfen.

use std::collections::HashSet;

use serde::Deserialize;

use crate::frage::{Aufgabe, Frage};

/// Alle Darstellungen, die es in der Werkstatt gibt. Eine Frage darf nur auf diese verweisen.
pub const BEKANNTE_DEMOS: [&str; 2] = ["bit-schalter", "passwort-rechner"];

/// Die Fragendateien. `include_str!` liest die Datei beim *Kompilieren* ein:
/// Der Text steckt danach in der App selbst, nichts wird aus dem Netz geladen.
const STUFEN: [(u8, &str, &str); 2] = [
    (1, "stufe-1.toml", include_str!("../fragen/stufe-1.toml")),
    (2, "stufe-2.toml", include_str!("../fragen/stufe-2.toml")),
];

/// So sieht eine TOML-Datei aus: eine Liste von `[[frage]]`-Blöcken.
#[derive(Deserialize)]
struct Datei {
    #[serde(default)]
    frage: Vec<RohFrage>,
}

/// Eine Frage, wie sie in der Datei steht. Die typabhängigen Felder sind alle
/// optional. Welche wirklich da sein müssen, entscheidet `umwandeln` je nach `typ`.
#[derive(Deserialize)]
struct RohFrage {
    id: String,
    thema: String,
    typ: String,
    text: String,
    erklaerung: String,
    demo: Option<String>,
    optionen: Option<Vec<String>>,
    richtig: Option<usize>,
    paare: Option<Vec<(String, String)>>,
    loesung: Option<i64>,
    einheit: Option<String>,
}

/// Lädt alle Fragen einer TOML-Datei und gibt ihnen die Stufe `stufe`.
/// `Result<…, String>` heißt: entweder die Fragen oder eine Fehlermeldung.
pub fn lade_fragen(toml_text: &str, stufe: u8) -> Result<Vec<Frage>, String> {
    // Das `?` am Ende bricht bei einem Fehler sofort ab und gibt ihn weiter.
    let datei: Datei = toml::from_str(toml_text).map_err(|fehler| format!("TOML-Fehler: {fehler}"))?;
    datei.frage.into_iter().map(|roh| umwandeln(roh, stufe)).collect()
}

fn fehlt(id: &str, feld: &str) -> String {
    format!("{id}: Feld `{feld}` fehlt")
}

fn umwandeln(roh: RohFrage, stufe: u8) -> Result<Frage, String> {
    let id = roh.id;
    let aufgabe = match roh.typ.as_str() {
        "auswahl" => Aufgabe::Auswahl {
            optionen: roh.optionen.ok_or_else(|| fehlt(&id, "optionen"))?,
            richtig: roh.richtig.ok_or_else(|| fehlt(&id, "richtig"))?,
        },
        "zuordnen" => Aufgabe::Zuordnen { paare: roh.paare.ok_or_else(|| fehlt(&id, "paare"))? },
        "zahl" => Aufgabe::Zahl {
            loesung: roh.loesung.ok_or_else(|| fehlt(&id, "loesung"))?,
            einheit: roh.einheit,
        },
        anderer => return Err(format!("{id}: unbekannter typ \"{anderer}\"")),
    };
    Ok(Frage { id, stufe, thema: roh.thema, text: roh.text, aufgabe, erklaerung: roh.erklaerung, demo: roh.demo })
}

/// Prüft inhaltliche Regeln, die TOML allein nicht erzwingt.
/// Gibt eine Liste der Probleme zurück. Leer heißt: alles in Ordnung.
pub fn pruefe_fragen(fragen: &[Frage], bekannte_demos: &[&str]) -> Vec<String> {
    let mut probleme = Vec::new();
    let mut gesehen = HashSet::new();
    for frage in fragen {
        let id = &frage.id;
        // `insert` gibt `false` zurück, wenn die id schon drin war.
        if !gesehen.insert(id.as_str()) {
            probleme.push(format!("{id}: id doppelt"));
        }
        if frage.text.trim().is_empty() {
            probleme.push(format!("{id}: Fragetext leer"));
        }
        if frage.erklaerung.trim().is_empty() {
            probleme.push(format!("{id}: Erklärung leer"));
        }
        match &frage.aufgabe {
            Aufgabe::Auswahl { optionen, richtig } => {
                if optionen.len() != 4 {
                    probleme.push(format!("{id}: braucht genau 4 Optionen, hat {}", optionen.len()));
                }
                if *richtig >= optionen.len() {
                    probleme.push(format!("{id}: richtig = {richtig} zeigt auf keine Option"));
                }
            }
            Aufgabe::Zuordnen { paare } => {
                if paare.len() < 3 {
                    probleme.push(format!("{id}: braucht mindestens 3 Paare, hat {}", paare.len()));
                }
                let links: HashSet<_> = paare.iter().map(|(l, _)| l).collect();
                let rechts: HashSet<_> = paare.iter().map(|(_, r)| r).collect();
                if links.len() != paare.len() || rechts.len() != paare.len() {
                    probleme.push(format!("{id}: ein Eintrag kommt mehrfach vor, Zuordnung wäre mehrdeutig"));
                }
            }
            Aufgabe::Zahl { .. } => {}
        }
        if let Some(demo) = &frage.demo {
            if !bekannte_demos.contains(&demo.as_str()) {
                probleme.push(format!("{id}: unbekannte Demo \"{demo}\""));
            }
        }
    }
    probleme
}

/// Alle eingebauten Fragen. Ist eine Datei kaputt, bricht das Programm mit
/// dem Dateinamen ab. Das fällt sofort im Test auf, nie erst auf dem Handy.
pub fn alle_fragen() -> Vec<Frage> {
    STUFEN
        .iter()
        .flat_map(|(stufe, name, text)| {
            lade_fragen(text, *stufe).unwrap_or_else(|fehler| panic!("{name}: {fehler}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frage::Aufgabe;

    const BEISPIEL: &str = include_str!("../tests/fixtures/beispiel.toml");

    #[test]
    fn laedt_alle_drei_typen() {
        let fragen = lade_fragen(BEISPIEL, 3).expect("Beispiel muss laden");
        assert_eq!(fragen.len(), 3);
        assert!(fragen.iter().all(|f| f.stufe == 3));
        assert!(matches!(fragen[0].aufgabe, Aufgabe::Auswahl { richtig: 0, .. }));
        assert_eq!(fragen[0].demo.as_deref(), Some("bit-schalter"));
        match &fragen[1].aufgabe {
            Aufgabe::Zuordnen { paare } => assert_eq!(paare[0], ("22".to_string(), "SSH".to_string())),
            andere => panic!("Zuordnen erwartet, bekam {andere:?}"),
        }
        assert!(matches!(&fragen[2].aufgabe, Aufgabe::Zahl { loesung: 256, einheit: Some(e) } if e == "Werte"));
    }

    #[test]
    fn leere_datei_ergibt_keine_fragen() {
        assert_eq!(lade_fragen("", 1).unwrap().len(), 0);
    }

    #[test]
    fn kaputtes_toml_gibt_fehler() {
        assert!(lade_fragen("[[frage]]\nid=", 1).is_err());
    }

    #[test]
    fn fehlendes_typfeld_nennt_die_id() {
        let text = "[[frage]]\nid = \"x1\"\nthema = \"T\"\ntyp = \"auswahl\"\ntext = \"?\"\nerklaerung = \"e\"\n";
        let fehler = lade_fragen(text, 1).unwrap_err();
        assert!(fehler.contains("x1") && fehler.contains("optionen"), "{fehler}");
    }

    #[test]
    fn unbekannter_typ_gibt_fehler() {
        let text = "[[frage]]\nid = \"x2\"\nthema = \"T\"\ntyp = \"raten\"\ntext = \"?\"\nerklaerung = \"e\"\n";
        assert!(lade_fragen(text, 1).unwrap_err().contains("raten"));
    }

    #[test]
    fn alle_fragen_sind_gueltig() {
        let fragen = alle_fragen();
        assert_eq!(pruefe_fragen(&fragen, &BEKANNTE_DEMOS), Vec::<String>::new());
        for stufe in 1..=2 {
            let anzahl = fragen.iter().filter(|f| f.stufe == stufe).count();
            assert!(anzahl >= 15, "Stufe {stufe} hat nur {anzahl} Fragen");
        }
        for demo in BEKANNTE_DEMOS {
            assert!(fragen.iter().any(|f| f.demo.as_deref() == Some(demo)), "keine Frage verweist auf {demo}");
        }
    }

    #[test]
    fn beispiel_ist_fehlerfrei() {
        let fragen = lade_fragen(BEISPIEL, 1).unwrap();
        assert_eq!(pruefe_fragen(&fragen, &BEKANNTE_DEMOS), Vec::<String>::new());
    }

    #[test]
    fn pruefe_findet_fehler() {
        let mut fragen = lade_fragen(BEISPIEL, 1).unwrap();
        // doppelte id
        let mut doppelt = fragen[2].clone();
        doppelt.erklaerung = "  ".into(); // zugleich leere Erklärung
        fragen.push(doppelt);
        // Auswahl mit 3 Optionen und ungültigem Index
        fragen[0].aufgabe = Aufgabe::Auswahl { optionen: vec!["a".into(), "b".into(), "c".into()], richtig: 4 };
        // unbekannte Demo
        fragen[1].demo = Some("gibt-es-nicht".into());
        // Zuordnen mit zu wenigen Paaren
        let mut wenig = fragen[1].clone();
        wenig.id = "t-wenig".into();
        wenig.demo = None;
        wenig.aufgabe = Aufgabe::Zuordnen { paare: vec![("a".into(), "1".into()), ("b".into(), "2".into())] };
        fragen.push(wenig);
        // Zuordnen mit doppelter rechter Seite
        let mut gleich = fragen[1].clone();
        gleich.id = "t-gleich".into();
        gleich.demo = None;
        gleich.aufgabe = Aufgabe::Zuordnen {
            paare: vec![("a".into(), "1".into()), ("b".into(), "1".into()), ("c".into(), "2".into())],
        };
        fragen.push(gleich);

        let probleme = pruefe_fragen(&fragen, &BEKANNTE_DEMOS);
        let hat = |id: &str, wort: &str| probleme.iter().any(|p| p.contains(id) && p.contains(wort));
        assert!(hat("t-zahl", "doppelt"), "{probleme:?}");
        assert!(hat("t-zahl", "Erklärung"), "{probleme:?}");
        assert!(hat("t-auswahl", "4 Optionen"), "{probleme:?}");
        assert!(hat("t-auswahl", "richtig"), "{probleme:?}");
        assert!(hat("t-zuordnen", "gibt-es-nicht"), "{probleme:?}");
        assert!(hat("t-wenig", "3 Paare"), "{probleme:?}");
        assert!(hat("t-gleich", "mehrfach"), "{probleme:?}");
        assert_eq!(probleme.len(), 7, "{probleme:?}");
    }
}
