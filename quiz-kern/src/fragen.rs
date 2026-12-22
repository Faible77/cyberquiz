//! Fragen aus TOML-Dateien laden und auf Fehler prüfen.

use std::collections::HashSet;

use serde::Deserialize;

use crate::frage::{Aufgabe, Frage};
use crate::rechnen::{pruefe_art, Art};
use crate::raster::{Grad, Thema};

/// Die Fragendateien, eine pro Feld des Rasters (5 Themen mal 3 Grade).
/// `include_str!` liest die Datei beim *Kompilieren* ein:
/// Der Text steckt danach in der App selbst, nichts wird aus dem Netz geladen.
/// Thema und Grad stehen hier, nicht in der Datei: Der Ort der Datei sagt, wohin die Fragen gehören.
const FELDER: [(Thema, Grad, &str, &str); 15] = [
    (Thema::Computer, Grad::Basic, "computer/basic.toml", include_str!("../fragen/computer/basic.toml")),
    (Thema::Computer, Grad::Advanced, "computer/advanced.toml", include_str!("../fragen/computer/advanced.toml")),
    (Thema::Computer, Grad::Expert, "computer/expert.toml", include_str!("../fragen/computer/expert.toml")),
    (Thema::Netzwerk, Grad::Basic, "netzwerk/basic.toml", include_str!("../fragen/netzwerk/basic.toml")),
    (Thema::Netzwerk, Grad::Advanced, "netzwerk/advanced.toml", include_str!("../fragen/netzwerk/advanced.toml")),
    (Thema::Netzwerk, Grad::Expert, "netzwerk/expert.toml", include_str!("../fragen/netzwerk/expert.toml")),
    (Thema::Cybersecurity, Grad::Basic, "cybersecurity/basic.toml", include_str!("../fragen/cybersecurity/basic.toml")),
    (Thema::Cybersecurity, Grad::Advanced, "cybersecurity/advanced.toml", include_str!("../fragen/cybersecurity/advanced.toml")),
    (Thema::Cybersecurity, Grad::Expert, "cybersecurity/expert.toml", include_str!("../fragen/cybersecurity/expert.toml")),
    (Thema::Kryptografie, Grad::Basic, "kryptografie/basic.toml", include_str!("../fragen/kryptografie/basic.toml")),
    (Thema::Kryptografie, Grad::Advanced, "kryptografie/advanced.toml", include_str!("../fragen/kryptografie/advanced.toml")),
    (Thema::Kryptografie, Grad::Expert, "kryptografie/expert.toml", include_str!("../fragen/kryptografie/expert.toml")),
    (Thema::BitcoinCore, Grad::Basic, "bitcoin-core/basic.toml", include_str!("../fragen/bitcoin-core/basic.toml")),
    (Thema::BitcoinCore, Grad::Advanced, "bitcoin-core/advanced.toml", include_str!("../fragen/bitcoin-core/advanced.toml")),
    (Thema::BitcoinCore, Grad::Expert, "bitcoin-core/expert.toml", include_str!("../fragen/bitcoin-core/expert.toml")),
];

/// So sieht eine TOML-Datei aus: eine Liste von `[[frage]]`-Blöcken.
/// `deny_unknown_fields`: Ein falscher Tabellenname wie `[[fragen]]` wäre sonst
/// eine stillschweigend leere Datei.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Datei {
    #[serde(default)]
    frage: Vec<RohFrage>,
}

/// Eine Frage, wie sie in der Datei steht. Die typabhängigen Felder sind alle
/// optional. Welche wirklich da sein müssen, entscheidet `umwandeln` je nach `typ`.
/// `deny_unknown_fields`: Ein Tippfehler wie `loesungg` oder ein altes `thema`-Feld
/// ist ein Fehler und wird nicht stillschweigend überlesen.
/// `text` und `erklaerung` sind bei `rechnen` verboten (werden erzeugt), sonst Pflicht;
/// darum sind sie hier `Option`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RohFrage {
    id: String,
    typ: String,
    text: Option<String>,
    erklaerung: Option<String>,
    demo: Option<String>,
    optionen: Option<Vec<String>>,
    richtig: Option<usize>,
    paare: Option<Vec<(String, String)>>,
    loesung: Option<i64>,
    einheit: Option<String>,
    /// Nur bei `rechnen`: fester Satz, der hinter die erzeugte Erklärung kommt.
    hinweis: Option<String>,
    // Nur für `typ = "rechnen"`:
    art: Option<String>,
    bits: Option<u32>,
    stellen: Option<u32>,
    praefix_von: Option<u32>,
    praefix_bis: Option<u32>,
    vorrat: Option<u32>,
    laenge_von: Option<u32>,
    laenge_bis: Option<u32>,
}

/// Lädt alle Fragen einer TOML-Datei und legt sie in das Feld `thema` / `grad`.
/// `Result<…, String>` heißt: entweder die Fragen oder eine Fehlermeldung.
pub fn lade_fragen(toml_text: &str, thema: Thema, grad: Grad) -> Result<Vec<Frage>, String> {
    // Das `?` am Ende bricht bei einem Fehler sofort ab und gibt ihn weiter.
    let datei: Datei = toml::from_str(toml_text).map_err(|fehler| format!("TOML-Fehler: {fehler}"))?;
    datei.frage.into_iter().map(|roh| umwandeln(roh, thema, grad)).collect()
}

fn fehlt(id: &str, feld: &str) -> String {
    format!("{id}: Feld `{feld}` fehlt")
}

/// Die Namen aller Felder, die in der Datei gesetzt sind und nicht in `erlaubt` stehen.
/// So wird aus einem vergessenen oder falschen Feld ein Fehler mit `id` und Feldname.
fn pruefe_felder(id: &str, roh: &RohFrage, erlaubt: &[&str], typ: &str) -> Result<(), String> {
    let gesetzt = [
        ("optionen", roh.optionen.is_some()),
        ("richtig", roh.richtig.is_some()),
        ("paare", roh.paare.is_some()),
        ("loesung", roh.loesung.is_some()),
        ("einheit", roh.einheit.is_some()),
        ("hinweis", roh.hinweis.is_some()),
        ("art", roh.art.is_some()),
        ("bits", roh.bits.is_some()),
        ("stellen", roh.stellen.is_some()),
        ("praefix_von", roh.praefix_von.is_some()),
        ("praefix_bis", roh.praefix_bis.is_some()),
        ("vorrat", roh.vorrat.is_some()),
        ("laenge_von", roh.laenge_von.is_some()),
        ("laenge_bis", roh.laenge_bis.is_some()),
    ];
    for (name, da) in gesetzt {
        if da && !erlaubt.contains(&name) {
            return Err(format!("{id}: Feld `{name}` gehört nicht zu {typ}"));
        }
    }
    Ok(())
}

fn umwandeln(roh: RohFrage, thema: Thema, grad: Grad) -> Result<Frage, String> {
    let id = roh.id.clone();
    if roh.typ == "rechnen" {
        return rechnen_umwandeln(roh, thema, grad);
    }
    let erlaubt: &[&str] = match roh.typ.as_str() {
        "auswahl" => &["optionen", "richtig"],
        "zuordnen" => &["paare"],
        "zahl" => &["loesung", "einheit"],
        anderer => return Err(format!("{id}: unbekannter typ \"{anderer}\"")),
    };
    pruefe_felder(&id, &roh, erlaubt, &format!("typ \"{}\"", roh.typ))?;
    let text = roh.text.ok_or_else(|| fehlt(&id, "text"))?;
    let erklaerung = roh.erklaerung.ok_or_else(|| fehlt(&id, "erklaerung"))?;
    let aufgabe = match roh.typ.as_str() {
        "auswahl" => Aufgabe::Auswahl {
            optionen: roh.optionen.ok_or_else(|| fehlt(&id, "optionen"))?,
            richtig: roh.richtig.ok_or_else(|| fehlt(&id, "richtig"))?,
        },
        "zuordnen" => Aufgabe::Zuordnen { paare: roh.paare.ok_or_else(|| fehlt(&id, "paare"))? },
        _ => Aufgabe::Zahl {
            loesung: roh.loesung.ok_or_else(|| fehlt(&id, "loesung"))?,
            einheit: roh.einheit,
        },
    };
    Ok(Frage { id, thema, grad, text, aufgabe, erklaerung, demo: roh.demo })
}

/// Eine Rechen-Vorlage. Text und Erklärung entstehen erst beim Konkretisieren;
/// als `text` steht hier die Beschreibung der Art.
fn rechnen_umwandeln(roh: RohFrage, thema: Thema, grad: Grad) -> Result<Frage, String> {
    let id = &roh.id;
    for (feld, da) in [("text", roh.text.is_some()), ("erklaerung", roh.erklaerung.is_some())] {
        if da {
            return Err(format!("{id}: Feld `{feld}` wird erzeugt und darf bei `rechnen` nicht in der Datei stehen"));
        }
    }
    let art_name = roh.art.as_deref().ok_or_else(|| fehlt(id, "art"))?;
    let erlaubt: &[&str] = match art_name {
        "binaer-zu-dezimal" => &["art", "bits", "hinweis"],
        "hex-zu-dezimal" => &["art", "stellen", "hinweis"],
        "subnetz-geraete" | "subnetz-anzahl" => &["art", "praefix_von", "praefix_bis", "hinweis"],
        "moeglichkeiten" => &["art", "vorrat", "laenge_von", "laenge_bis", "hinweis"],
        anders => return Err(format!("{id}: unbekannte art \"{anders}\"")),
    };
    pruefe_felder(id, &roh, erlaubt, &format!("art \"{art_name}\""))?;
    // Pflichtfelder der Art: das erste fehlende wird mit seinem Namen gemeldet.
    let wert = |name: &str, feld: Option<u32>| feld.ok_or_else(|| fehlt(id, name));
    let art = match art_name {
        "binaer-zu-dezimal" => Art::BinaerZuDezimal { bits: wert("bits", roh.bits)? },
        "hex-zu-dezimal" => Art::HexZuDezimal { stellen: wert("stellen", roh.stellen)? },
        "subnetz-geraete" => Art::SubnetzGeraete {
            praefix_von: wert("praefix_von", roh.praefix_von)?,
            praefix_bis: wert("praefix_bis", roh.praefix_bis)?,
        },
        "subnetz-anzahl" => Art::SubnetzAnzahl {
            praefix_von: wert("praefix_von", roh.praefix_von)?,
            praefix_bis: wert("praefix_bis", roh.praefix_bis)?,
        },
        _ => Art::Moeglichkeiten {
            vorrat: wert("vorrat", roh.vorrat)?,
            laenge_von: wert("laenge_von", roh.laenge_von)?,
            laenge_bis: wert("laenge_bis", roh.laenge_bis)?,
        },
    };
    Ok(Frage {
        id: roh.id.clone(),
        thema,
        grad,
        text: art.beschreibung(),
        aufgabe: Aufgabe::Rechnen { art },
        // Die Erklärung der Vorlage ist nur der feste Hinweis, `konkretisiere` hängt ihn an.
        erklaerung: roh.hinweis.unwrap_or_default(),
        demo: roh.demo,
    })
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
        // Bei einer Vorlage ist die Erklärung absichtlich leer, sie wird erst erzeugt.
        if frage.erklaerung.trim().is_empty() && !matches!(frage.aufgabe, Aufgabe::Rechnen { .. }) {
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
                // Zwei gleiche Optionen (ohne Leerzeichen am Rand) wären nicht unterscheidbar.
                let verschieden: HashSet<_> = optionen.iter().map(|option| option.trim()).collect();
                if verschieden.len() != optionen.len() {
                    probleme.push(format!("{id}: Option doppelt"));
                }
            }
            Aufgabe::Zuordnen { paare } => {
                if paare.len() < 3 {
                    probleme.push(format!("{id}: braucht mindestens 3 Paare, hat {}", paare.len()));
                }
                if paare.len() > 6 {
                    probleme.push(format!("{id}: höchstens 6 Paare, hat {}", paare.len()));
                }
                let links: HashSet<_> = paare.iter().map(|(l, _)| l).collect();
                let rechts: HashSet<_> = paare.iter().map(|(_, r)| r).collect();
                if links.len() != paare.len() || rechts.len() != paare.len() {
                    probleme.push(format!("{id}: ein Eintrag kommt mehrfach vor, Zuordnung wäre mehrdeutig"));
                }
            }
            Aufgabe::Zahl { .. } => {}
            Aufgabe::Rechnen { art } => {
                if let Err(fehler) = pruefe_art(art) {
                    probleme.push(format!("{id}: {fehler}"));
                }
            }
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
    FELDER
        .iter()
        .flat_map(|(thema, grad, name, text)| {
            lade_fragen(text, *thema, *grad).unwrap_or_else(|fehler| panic!("{name}: {fehler}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demos::demo_ids;
    use crate::frage::Aufgabe;
    use crate::raster::{Grad, Thema};

    const BEISPIEL: &str = include_str!("../tests/fixtures/beispiel.toml");

    #[test]
    fn laedt_alle_drei_typen() {
        let fragen = lade_fragen(BEISPIEL, Thema::Netzwerk, Grad::Advanced).expect("Beispiel muss laden");
        assert_eq!(fragen.len(), 4);
        assert!(fragen.iter().all(|f| f.thema == Thema::Netzwerk && f.grad == Grad::Advanced));
        assert!(matches!(fragen[0].aufgabe, Aufgabe::Auswahl { richtig: 0, .. }));
        assert_eq!(fragen[0].demo.as_deref(), Some("bit-schalter"));
        match &fragen[1].aufgabe {
            Aufgabe::Zuordnen { paare } => assert_eq!(paare[0], ("22".to_string(), "SSH".to_string())),
            andere => panic!("Zuordnen erwartet, bekam {andere:?}"),
        }
        assert!(matches!(&fragen[2].aufgabe, Aufgabe::Zahl { loesung: 256, einheit: Some(e) } if e == "Werte"));
        assert_eq!(fragen[3].id, "t-rechnen");
    }

    const RECHNEN_KOPF: &str = "[[frage]]\nid = \"r1\"\ntyp = \"rechnen\"\n";

    #[test]
    fn rechnen_laedt_aus_toml() {
        let fragen = lade_fragen(BEISPIEL, Thema::Computer, Grad::Basic).unwrap();
        let vorlage = fragen.iter().find(|f| f.id == "t-rechnen").unwrap();
        assert_eq!(vorlage.aufgabe, Aufgabe::Rechnen { art: Art::BinaerZuDezimal { bits: 4 } });
        assert_eq!(vorlage.text, "Rechenfrage: Binär → Dezimal, 4 Bit");
        assert_eq!(vorlage.erklaerung, "");
        // Alle fünf Arten lassen sich laden.
        for (zeilen, erwartet) in [
            ("art = \"hex-zu-dezimal\"\nstellen = 2", Art::HexZuDezimal { stellen: 2 }),
            ("art = \"subnetz-geraete\"\npraefix_von = 8\npraefix_bis = 30",
             Art::SubnetzGeraete { praefix_von: 8, praefix_bis: 30 }),
            ("art = \"subnetz-anzahl\"\npraefix_von = 8\npraefix_bis = 29",
             Art::SubnetzAnzahl { praefix_von: 8, praefix_bis: 29 }),
            ("art = \"moeglichkeiten\"\nvorrat = 10\nlaenge_von = 3\nlaenge_bis = 6",
             Art::Moeglichkeiten { vorrat: 10, laenge_von: 3, laenge_bis: 6 }),
        ] {
            let text = format!("{RECHNEN_KOPF}{zeilen}\n");
            let f = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap();
            assert_eq!(f[0].aufgabe, Aufgabe::Rechnen { art: erwartet });
        }
    }

    #[test]
    fn hinweis_nur_bei_rechnen() {
        let text = format!("{RECHNEN_KOPF}art = \"binaer-zu-dezimal\"\nbits = 4\nhinweis = \"Merke.\"\n");
        let f = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap();
        assert_eq!(f[0].erklaerung, "Merke.");
        let text = "[[frage]]\nid = \"z3\"\ntyp = \"zahl\"\ntext = \"?\"\nerklaerung = \"e\"\nloesung = 1\nhinweis = \"x\"\n";
        let fehler = lade_fragen(text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("z3") && fehler.contains("hinweis"), "{fehler}");
    }

    #[test]
    fn rechnen_mit_text_ist_fehler() {
        for feld in ["text = \"?\"", "erklaerung = \"e\""] {
            let text = format!("{RECHNEN_KOPF}art = \"binaer-zu-dezimal\"\nbits = 4\n{feld}\n");
            let fehler = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap_err();
            assert!(fehler.contains("r1") && fehler.contains("wird erzeugt"), "{fehler}");
        }
    }

    #[test]
    fn rechnen_mit_fremdem_feld_ist_fehler() {
        let text = format!("{RECHNEN_KOPF}art = \"subnetz-geraete\"\npraefix_von = 8\npraefix_bis = 30\nbits = 4\n");
        let fehler = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("r1") && fehler.contains("bits"), "{fehler}");
        // Auch Felder anderer Typen gehören nicht zu `rechnen`.
        let text = format!("{RECHNEN_KOPF}art = \"binaer-zu-dezimal\"\nbits = 4\nloesung = 5\n");
        let fehler = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("r1") && fehler.contains("loesung"), "{fehler}");
    }

    #[test]
    fn rechnen_feld_bei_anderem_typ_ist_fehler() {
        let text = "[[frage]]\nid = \"z1\"\ntyp = \"zahl\"\ntext = \"?\"\nerklaerung = \"e\"\nloesung = 1\nbits = 4\n";
        let fehler = lade_fragen(text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("z1") && fehler.contains("bits"), "{fehler}");
    }

    #[test]
    fn rechnen_fehlendes_feld_und_fehlende_art() {
        let text = format!("{RECHNEN_KOPF}art = \"hex-zu-dezimal\"\n");
        let fehler = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("r1") && fehler.contains("stellen"), "{fehler}");
        let fehler = lade_fragen(RECHNEN_KOPF, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("r1") && fehler.contains("art"), "{fehler}");
    }

    #[test]
    fn unbekannte_art_ist_fehler() {
        let text = format!("{RECHNEN_KOPF}art = \"wurzel\"\n");
        let fehler = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("r1") && fehler.contains("wurzel"), "{fehler}");
    }

    #[test]
    fn andere_typen_brauchen_text_und_erklaerung() {
        let text = "[[frage]]\nid = \"z2\"\ntyp = \"zahl\"\nloesung = 1\nerklaerung = \"e\"\n";
        let fehler = lade_fragen(text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("z2") && fehler.contains("text"), "{fehler}");
    }

    #[test]
    fn pruefe_fragen_prueft_die_art() {
        let text = format!("{RECHNEN_KOPF}art = \"binaer-zu-dezimal\"\nbits = 40\n");
        let fragen = lade_fragen(&text, Thema::Computer, Grad::Basic).unwrap();
        let probleme = pruefe_fragen(&fragen, &demo_ids());
        assert_eq!(probleme.len(), 1, "{probleme:?}");
        assert!(probleme[0].contains("r1") && probleme[0].contains("bits"), "{probleme:?}");
    }

    #[test]
    fn falscher_tabellenname_ist_fehler() {
        // `[[fragen]]` statt `[[frage]]` würde sonst still zu einer leeren Datei.
        let text = "[[fragen]]\nid = \"x\"\n";
        assert!(lade_fragen(text, Thema::Computer, Grad::Basic).is_err());
    }

    #[test]
    fn leere_datei_ergibt_keine_fragen() {
        assert_eq!(lade_fragen("", Thema::Computer, Grad::Basic).unwrap().len(), 0);
    }

    #[test]
    fn kaputtes_toml_gibt_fehler() {
        assert!(lade_fragen("[[frage]]\nid=", Thema::Computer, Grad::Basic).is_err());
    }

    #[test]
    fn fehlendes_typfeld_nennt_die_id() {
        let text = "[[frage]]\nid = \"x1\"\ntyp = \"auswahl\"\ntext = \"?\"\nerklaerung = \"e\"\n";
        let fehler = lade_fragen(text, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("x1") && fehler.contains("optionen"), "{fehler}");
    }

    #[test]
    fn unbekannter_typ_gibt_fehler() {
        let text = "[[frage]]\nid = \"x2\"\ntyp = \"raten\"\ntext = \"?\"\nerklaerung = \"e\"\n";
        assert!(lade_fragen(text, Thema::Computer, Grad::Basic).unwrap_err().contains("raten"));
    }

    #[test]
    fn unbekanntes_feld_gibt_fehler() {
        let kopf = "[[frage]]\nid = \"x3\"\ntyp = \"auswahl\"\ntext = \"?\"\nerklaerung = \"e\"\n";
        let tippfehler = format!("{kopf}optionen = [\"a\", \"b\", \"c\", \"d\"]\nloesungg = 3\n");
        let fehler = lade_fragen(&tippfehler, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("loesungg"), "{fehler}");
        // Ein `thema`-Feld in der Datei ist nicht mehr erlaubt: Das Thema steckt im Dateipfad.
        let mit_thema = format!("{kopf}thema = \"Computer\"\n");
        let fehler = lade_fragen(&mit_thema, Thema::Computer, Grad::Basic).unwrap_err();
        assert!(fehler.contains("thema"), "{fehler}");
    }

    #[test]
    fn alle_fragen_sind_gueltig() {
        let fragen = alle_fragen();
        assert_eq!(pruefe_fragen(&fragen, &demo_ids()), Vec::<String>::new());
        // Mindestzahl je Basic-Feld: so viele Fragen wie vor dem Umbau (Inhalts-Tasks heben auf 18).
        for (thema, mindestens) in [(Thema::Computer, 18), (Thema::Netzwerk, 18), (Thema::Cybersecurity, 18), (Thema::Kryptografie, 18), (Thema::BitcoinCore, 18)] {
            let anzahl = fragen.iter().filter(|f| f.thema == thema && f.grad == Grad::Basic).count();
            assert!(anzahl >= mindestens, "{} Basic hat nur {anzahl} Fragen", thema.titel());
        }
        for demo in demo_ids() {
            assert!(fragen.iter().any(|f| f.demo.as_deref() == Some(demo)), "keine Frage verweist auf {demo}");
        }
    }

    #[test]
    fn bestehende_ids_bleiben() {
        use crate::testhilfe::ALTE_IDS;
        let vorhanden: HashSet<String> = alle_fragen().into_iter().map(|f| f.id).collect();
        for id in ALTE_IDS {
            assert!(vorhanden.contains(id), "id {id} ist verloren gegangen");
        }
    }

    #[test]
    fn beispiel_ist_fehlerfrei() {
        let fragen = lade_fragen(BEISPIEL, Thema::Computer, Grad::Basic).unwrap();
        assert_eq!(pruefe_fragen(&fragen, &demo_ids()), Vec::<String>::new());
    }

    #[test]
    fn pruefe_findet_fehler() {
        let mut fragen = lade_fragen(BEISPIEL, Thema::Computer, Grad::Basic).unwrap();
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
        // Auswahl mit zwei gleichen Optionen (nach trim)
        let mut zwilling = fragen[0].clone();
        zwilling.id = "t-zwilling".into();
        zwilling.aufgabe = Aufgabe::Auswahl {
            optionen: vec!["a".into(), "a ".into(), "c".into(), "d".into()],
            richtig: 0,
        };
        fragen.push(zwilling);
        // Zuordnen mit 7 Paaren
        let mut viele = fragen[1].clone();
        viele.id = "t-viele".into();
        viele.demo = None;
        viele.aufgabe = Aufgabe::Zuordnen {
            paare: (0..7).map(|i| (format!("l{i}"), format!("r{i}"))).collect(),
        };
        fragen.push(viele);

        let probleme = pruefe_fragen(&fragen, &demo_ids());
        let hat = |id: &str, wort: &str| probleme.iter().any(|p| p.contains(id) && p.contains(wort));
        assert!(hat("t-zahl", "doppelt"), "{probleme:?}");
        assert!(hat("t-zahl", "Erklärung"), "{probleme:?}");
        assert!(hat("t-auswahl", "4 Optionen"), "{probleme:?}");
        assert!(hat("t-auswahl", "richtig"), "{probleme:?}");
        assert!(hat("t-zuordnen", "gibt-es-nicht"), "{probleme:?}");
        assert!(hat("t-wenig", "3 Paare"), "{probleme:?}");
        assert!(hat("t-gleich", "mehrfach"), "{probleme:?}");
        assert!(hat("t-zwilling", "Option doppelt"), "{probleme:?}");
        assert!(hat("t-viele", "höchstens 6 Paare"), "{probleme:?}");
        assert_eq!(probleme.len(), 9, "{probleme:?}");
    }
}
