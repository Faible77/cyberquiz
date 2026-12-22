//! Rechenfragen, die sich selbst erzeugen.
//!
//! In der Fragendatei steht nur eine *Vorlage* (`Aufgabe::Rechnen`) mit einer festen `id`
//! und einer `Art`, zum Beispiel „Binär → Dezimal mit 8 Bit“. Mit einem Startwert (`seed`)
//! macht `konkretisiere` daraus eine ganz gewöhnliche Zahl-Frage mit erzeugtem Text,
//! erzeugter Lösung und Erklärung. Gleicher Startwert, gleiche Frage: Das hält Tests stabil.
//! Der Lernstand merkt sich nur die `id`, nie die Zahlen.

use crate::frage::{Aufgabe, Frage};
use crate::passwort::mit_tausenderpunkten;
use crate::zufall::Zufall;

/// Welche Sorte Rechenfrage, mit dem Spielraum, in dem die Zahlen liegen dürfen.
/// Eine Variante pro Sorte, jede trägt genau die Felder, die sie braucht.
#[derive(Debug, Clone, PartialEq)]
pub enum Art {
    BinaerZuDezimal { bits: u32 },
    HexZuDezimal { stellen: u32 },
    SubnetzGeraete { praefix_von: u32, praefix_bis: u32 },
    SubnetzAnzahl { praefix_von: u32, praefix_bis: u32 },
    Moeglichkeiten { vorrat: u32, laenge_von: u32, laenge_bis: u32 },
}

/// Prüft, ob der Spielraum einer Art sinnvoll ist und nichts überläuft.
/// Wird beim Prüfen der Fragen aufgerufen, damit `konkretisiere` nie auf Unsinn trifft.
pub fn pruefe_art(art: &Art) -> Result<(), String> {
    match *art {
        Art::BinaerZuDezimal { bits } => {
            if !(2..=16).contains(&bits) {
                return Err(format!("bits = {bits}: erlaubt sind 2 bis 16"));
            }
        }
        Art::HexZuDezimal { stellen } => {
            if !(1..=4).contains(&stellen) {
                return Err(format!("stellen = {stellen}: erlaubt sind 1 bis 4"));
            }
        }
        Art::SubnetzGeraete { praefix_von, praefix_bis } => {
            pruefe_praefixe(praefix_von, praefix_bis, 30)?;
        }
        Art::SubnetzAnzahl { praefix_von, praefix_bis } => {
            pruefe_praefixe(praefix_von, praefix_bis, 29)?;
        }
        Art::Moeglichkeiten { vorrat, laenge_von, laenge_bis } => {
            if ![2, 10, 26].contains(&vorrat) {
                return Err(format!("vorrat = {vorrat}: erlaubt sind 2, 10 und 26"));
            }
            if laenge_von < 1 || laenge_von > laenge_bis {
                return Err(format!("laenge_von = {laenge_von}, laenge_bis = {laenge_bis}: es muss 1 <= von <= bis gelten"));
            }
            // `checked_pow` gibt `None` zurück, wenn das Ergebnis nicht in i64 passt,
            // statt (wie `pow`) im Debug-Build abzustürzen oder im Release still zu überlaufen.
            if (vorrat as i64).checked_pow(laenge_bis).is_none() {
                return Err(format!("{vorrat}^{laenge_bis} passt nicht in eine 64-Bit-Zahl"));
            }
        }
    }
    Ok(())
}

fn pruefe_praefixe(von: u32, bis: u32, hoechstens: u32) -> Result<(), String> {
    if von < 8 || von > bis || bis > hoechstens {
        return Err(format!("praefix_von = {von}, praefix_bis = {bis}: es muss 8 <= von <= bis <= {hoechstens} gelten"));
    }
    Ok(())
}

impl Art {
    /// Ein kurzer Satz, den der Lader als `text` der Vorlage einträgt.
    /// Gesehen wird er nur in der Fragenliste, nie von der Spielerin.
    pub fn beschreibung(&self) -> String {
        match *self {
            Art::BinaerZuDezimal { bits } => format!("Rechenfrage: Binär → Dezimal, {bits} Bit"),
            Art::HexZuDezimal { stellen } => format!("Rechenfrage: Hex → Dezimal, {stellen} Stellen"),
            Art::SubnetzGeraete { praefix_von, praefix_bis } => {
                format!("Rechenfrage: Geräte-Adressen im Subnetz, /{praefix_von} bis /{praefix_bis}")
            }
            Art::SubnetzAnzahl { praefix_von, praefix_bis } => {
                format!("Rechenfrage: Anzahl Teilnetze, größeres Netz /{praefix_von} bis /{praefix_bis}")
            }
            Art::Moeglichkeiten { vorrat, laenge_von, laenge_bis } => {
                let was = match vorrat {
                    2 => "Bit",
                    10 => "PIN-Stellen",
                    _ => "Kleinbuchstaben",
                };
                format!("Rechenfrage: Möglichkeiten, {was}, {laenge_von} bis {laenge_bis} Stellen")
            }
        }
    }
}

/// Macht aus einer Vorlage mit einem Startwert eine gewöhnliche Zahl-Frage.
/// `id`, Thema, Grad und Demo bleiben. Alle anderen Fragen kommen unverändert zurück.
pub fn konkretisiere(frage: &Frage, seed: u64) -> Frage {
    let Aufgabe::Rechnen { art } = &frage.aufgabe else {
        return frage.clone();
    };
    let mut zufall = Zufall::neu(seed);
    let (text, loesung, einheit, erklaerung) = match *art {
        Art::BinaerZuDezimal { bits } => binaer(&mut zufall, bits),
        Art::HexZuDezimal { stellen } => hex(&mut zufall, stellen),
        Art::SubnetzGeraete { praefix_von, praefix_bis } => {
            subnetz_geraete(&mut zufall, praefix_von, praefix_bis)
        }
        Art::SubnetzAnzahl { praefix_von, praefix_bis } => {
            subnetz_anzahl(&mut zufall, praefix_von, praefix_bis)
        }
        Art::Moeglichkeiten { vorrat, laenge_von, laenge_bis } => {
            moeglichkeiten(&mut zufall, vorrat, laenge_von, laenge_bis)
        }
    };
    // Der feste Hinweis der Vorlage (siehe `hinweis` in der Datei) kommt als eigener Satz ans Ende.
    let erklaerung = if frage.erklaerung.trim().is_empty() {
        erklaerung
    } else {
        format!("{erklaerung} {}", frage.erklaerung)
    };
    Frage {
        text,
        aufgabe: Aufgabe::Zahl { loesung, einheit: einheit.map(String::from) },
        erklaerung,
        ..frage.clone()
    }
}

/// Text, Lösung, Einheit und Erklärung einer erzeugten Frage.
type Erzeugt = (String, i64, Option<&'static str>, String);

/// 2⁸ als "2⁸": Exponent mit hochgestellten Ziffern.
fn hoch(basis: u64, exponent: u32) -> String {
    const HOCH: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let hochgestellt: String = exponent
        .to_string()
        .chars()
        .map(|ziffer| HOCH[ziffer.to_digit(10).unwrap() as usize])
        .collect();
    format!("{basis}{hochgestellt}")
}

fn zahl(wert: i64) -> String {
    mit_tausenderpunkten(wert as u64)
}

fn binaer(zufall: &mut Zufall, bits: u32) -> Erzeugt {
    // Das höchste Bit ist immer 1, damit die Zahl wirklich `bits` Stellen hat.
    let oben = 1u64 << (bits - 1);
    let wert = oben + zufall.zwischen(0, oben - 1);
    let ziffern = format!("{wert:0breite$b}", breite = bits as usize);
    // In Vierergruppen von rechts: 1011 0010 liest sich besser als 10110010.
    let mut gruppiert = String::new();
    for (i, ziffer) in ziffern.chars().enumerate() {
        if i > 0 && (ziffern.len() - i) % 4 == 0 {
            gruppiert.push(' ');
        }
        gruppiert.push(ziffer);
    }
    // Die Stellenwerte der gesetzten Bits, von links nach rechts.
    let summanden: Vec<String> = (0..bits)
        .rev()
        .filter(|stelle| wert >> stelle & 1 == 1)
        .map(|stelle| mit_tausenderpunkten(1 << stelle))
        .collect();
    let erklaerung = format!(
        "Die gesetzten Bits haben die Stellenwerte {} = {}.",
        summanden.join(" + "),
        mit_tausenderpunkten(wert)
    );
    (
        format!("Welche Dezimalzahl ergibt die Binärzahl {gruppiert}?"),
        wert as i64,
        None,
        erklaerung,
    )
}

fn hex(zufall: &mut Zufall, stellen: u32) -> Erzeugt {
    // Ziffern von links nach rechts. Die erste ist nie 0. Bei einer Stelle nur A–F,
    // sonst wäre es keine Hex-Aufgabe, sondern eine Ziffer.
    let mut ziffern = Vec::new();
    for position in 0..stellen {
        let kleinste = if position > 0 {
            0
        } else if stellen == 1 {
            10
        } else {
            1
        };
        ziffern.push(zufall.zwischen(kleinste, 15) as u32);
    }
    let wert = ziffern.iter().fold(0u64, |summe, &z| summe * 16 + z as u64);
    let schreibweise: String = ziffern
        .iter()
        .map(|&z| char::from_digit(z, 16).unwrap().to_ascii_uppercase())
        .collect();
    // Buchstaben-Ziffern, einmal je Buchstabe, in der Reihenfolge des Auftretens.
    let mut buchstaben: Vec<String> = Vec::new();
    for &z in &ziffern {
        let eintrag = format!("{} = {z}", char::from_digit(z, 16).unwrap().to_ascii_uppercase());
        if z >= 10 && !buchstaben.contains(&eintrag) {
            buchstaben.push(eintrag);
        }
    }
    let erklaerung = if stellen == 1 {
        format!("Eine Hex-Stelle zählt bis 15: {}.", buchstaben.join(", "))
    } else {
        let summanden: Vec<String> = ziffern
            .iter()
            .enumerate()
            .map(|(i, z)| match stellen - 1 - i as u32 {
                0 => z.to_string(),
                1 => format!("{z} · 16"),
                hoch_n => format!("{z} · {}", hoch(16, hoch_n)),
            })
            .collect();
        let merkhilfe = if buchstaben.is_empty() {
            String::new()
        } else {
            format!(" ({})", buchstaben.join(", "))
        };
        format!("{} = {}{merkhilfe}", summanden.join(" + "), mit_tausenderpunkten(wert))
    };
    (
        format!("Welche Dezimalzahl ergibt 0x{schreibweise}?"),
        wert as i64,
        None,
        erklaerung,
    )
}

fn subnetz_geraete(zufall: &mut Zufall, von: u32, bis: u32) -> Erzeugt {
    let praefix = zufall.zwischen(von as u64, bis as u64) as u32;
    let geraetebits = 32 - praefix;
    let adressen = 1i64 << geraetebits;
    let erklaerung = format!(
        "32 − {praefix} = {geraetebits} Bit für Geräte: {} = {}, minus Netz- und Broadcast-Adresse = {}.",
        hoch(2, geraetebits),
        zahl(adressen),
        zahl(adressen - 2)
    );
    (
        format!("Wie viele Geräte-Adressen hat ein /{praefix}-Netz?"),
        adressen - 2,
        Some("Adressen"),
        erklaerung,
    )
}

fn subnetz_anzahl(zufall: &mut Zufall, von: u32, bis: u32) -> Erzeugt {
    let gross = zufall.zwischen(von as u64, bis as u64) as u32;
    // Das kleinere Netz hat höchstens 8 Bit mehr, aber nie mehr als /30.
    let klein = zufall.zwischen(gross as u64 + 1, (gross as u64 + 8).min(30)) as u32;
    let unterschied = klein - gross;
    let netze = 1i64 << unterschied;
    let erklaerung = format!(
        "/{klein} hat {klein} − {gross} = {unterschied} Bit mehr für das Netz: {} = {}.",
        hoch(2, unterschied),
        zahl(netze)
    );
    (
        format!("Wie viele /{klein}-Netze passen in ein /{gross}-Netz?"),
        netze,
        Some("Netze"),
        erklaerung,
    )
}

fn moeglichkeiten(zufall: &mut Zufall, vorrat: u32, von: u32, bis: u32) -> Erzeugt {
    let laenge = zufall.zwischen(von as u64, bis as u64) as u32;
    // `pruefe_art` hat vorher sichergestellt, dass das in i64 passt.
    let anzahl = (vorrat as i64).pow(laenge);
    let (text, einheit) = match vorrat {
        2 => (
            format!(
                "Wie viele verschiedene Werte {} {laenge} Bit darstellen?",
                if laenge == 1 { "kann" } else { "können" }
            ),
            "Werte",
        ),
        10 => (
            format!(
                "Wie viele verschiedene PINs mit {laenge} {} (Ziffern 0–9) gibt es?",
                if laenge == 1 { "Stelle" } else { "Stellen" }
            ),
            "PINs",
        ),
        _ => (
            format!(
                "Wie viele verschiedene Passwörter aus {laenge} {} (a–z) gibt es?",
                if laenge == 1 { "Kleinbuchstabe" } else { "Kleinbuchstaben" }
            ),
            "Passwörter",
        ),
    };
    let erklaerung = format!(
        "{vorrat} Möglichkeiten pro Stelle, {laenge} {}: {} = {}.",
        if laenge == 1 { "Stelle" } else { "Stellen" },
        hoch(vorrat as u64, laenge),
        zahl(anzahl)
    );
    (text, anzahl, Some(einheit), erklaerung)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frage::Aufgabe;
    use crate::passwort::mit_tausenderpunkten;
    use crate::raster::{Grad, Thema};

    /// Alle Seeds, die die Tests durchprobieren: 1..=2000 und dieselben um 11 Bit
    /// nach links geschoben (Browser-Startwerte haben unten viele Null-Bits).
    fn seeds() -> Vec<u64> {
        (1..=2000u64).flat_map(|s| [s, s << 11]).collect()
    }

    fn vorlage(art: Art) -> Frage {
        Frage {
            id: "v".into(),
            thema: Thema::Computer,
            grad: Grad::Basic,
            text: art.beschreibung(),
            aufgabe: Aufgabe::Rechnen { art },
            erklaerung: String::new(),
            demo: Some("bit-schalter".into()),
        }
    }

    /// Macht aus einer Art die konkrete Frage und gibt Text, Lösung und Erklärung zurück.
    fn erzeuge(art: &Art, seed: u64) -> (Frage, i64) {
        let f = konkretisiere(&vorlage(art.clone()), seed);
        match f.aufgabe {
            Aufgabe::Zahl { loesung, .. } => (f.clone(), loesung),
            ref andere => panic!("Zahl erwartet, bekam {andere:?}"),
        }
    }

    /// Alle Zeichen hinter `marke` bis zum Fragezeichen, ohne Leerzeichen.
    fn nach(text: &str, marke: &str) -> String {
        let rest = text.rsplit(marke).next().unwrap();
        rest.trim_end_matches('?').split_whitespace().collect()
    }

    #[test]
    fn binaer_loesung_unabhaengig_geprueft() {
        for bits in [2u32, 4, 8, 16] {
            for seed in seeds() {
                let (f, loesung) = erzeuge(&Art::BinaerZuDezimal { bits }, seed);
                let ziffern = nach(&f.text, "Binärzahl ");
                assert_eq!(ziffern.len(), bits as usize, "{}", f.text);
                assert!(ziffern.starts_with('1'), "{}", f.text);
                assert_eq!(i64::from_str_radix(&ziffern, 2).unwrap(), loesung, "{}", f.text);
            }
        }
    }

    #[test]
    fn binaer_gruppiert_von_rechts() {
        let (f, _) = erzeuge(&Art::BinaerZuDezimal { bits: 6 }, 1);
        let gruppen: Vec<usize> = f.text.trim_end_matches('?').rsplit("Binärzahl ").next().unwrap()
            .split(' ').map(str::len).collect();
        assert_eq!(gruppen, vec![2, 4], "{}", f.text);
    }

    #[test]
    fn hex_loesung_unabhaengig_geprueft() {
        for stellen in 1u32..=4 {
            for seed in seeds() {
                let (f, loesung) = erzeuge(&Art::HexZuDezimal { stellen }, seed);
                let ziffern = nach(&f.text, "0x");
                assert_eq!(ziffern.len(), stellen as usize, "{}", f.text);
                assert!(!ziffern.starts_with('0'), "{}", f.text);
                assert_eq!(i64::from_str_radix(&ziffern, 16).unwrap(), loesung, "{}", f.text);
                if stellen == 1 {
                    assert!((10..=15).contains(&loesung), "{loesung}");
                }
            }
        }
    }

    #[test]
    fn subnetz_geraete_raender() {
        let (mut min, mut max) = (i64::MAX, 0);
        for seed in seeds() {
            let (f, loesung) = erzeuge(&Art::SubnetzGeraete { praefix_von: 8, praefix_bis: 30 }, seed);
            let p: u32 = f.text.split('/').nth(1).unwrap().split('-').next().unwrap().parse().unwrap();
            assert!((8..=30).contains(&p), "{}", f.text);
            assert_eq!(loesung, (1i64 << (32 - p)) - 2);
            min = min.min(loesung);
            max = max.max(loesung);
        }
        assert_eq!(max, 16_777_214);
        assert_eq!(min, 2);
        // Bei festem Präfix kommt genau der erwartete Wert.
        let (_, l) = erzeuge(&Art::SubnetzGeraete { praefix_von: 24, praefix_bis: 24 }, 5);
        assert_eq!(l, 254);
    }

    #[test]
    fn subnetz_anzahl_raender() {
        for seed in seeds() {
            let (f, loesung) = erzeuge(&Art::SubnetzAnzahl { praefix_von: 8, praefix_bis: 29 }, seed);
            // Text: "Wie viele /b-Netze passen in ein /a-Netz?"
            let zahlen: Vec<u32> = f.text.split('/').skip(1)
                .map(|t| t.split('-').next().unwrap().parse().unwrap()).collect();
            let (b, a) = (zahlen[0], zahlen[1]);
            assert!((8..=29).contains(&a), "{}", f.text);
            assert!(b > a && b <= 30 && b <= a + 8, "{}", f.text);
            assert_eq!(loesung, 1i64 << (b - a));
        }
    }

    #[test]
    fn moeglichkeiten_ohne_ueberlauf() {
        // Größte erlaubte Länge für 26 Buchstaben: 26^13 passt in i64, 26^14 nicht.
        let art = Art::Moeglichkeiten { vorrat: 26, laenge_von: 13, laenge_bis: 13 };
        assert_eq!(pruefe_art(&art), Ok(()));
        let (f, loesung) = erzeuge(&Art::Moeglichkeiten { vorrat: 26, laenge_von: 1, laenge_bis: 13 }, 3);
        assert!(loesung > 0);
        assert!(f.text.contains("Kleinbuchstabe"), "{}", f.text);
        assert_eq!(erzeuge(&art, 1).1, 26i64.pow(13));
        for seed in seeds() {
            assert!(erzeuge(&Art::Moeglichkeiten { vorrat: 26, laenge_von: 10, laenge_bis: 13 }, seed).1 > 0);
        }
        assert!(pruefe_art(&Art::Moeglichkeiten { vorrat: 26, laenge_von: 1, laenge_bis: 14 }).is_err());
        assert!(pruefe_art(&Art::Moeglichkeiten { vorrat: 7, laenge_von: 1, laenge_bis: 3 }).is_err());
        assert!(pruefe_art(&Art::Moeglichkeiten { vorrat: 2, laenge_von: 1, laenge_bis: 62 }).is_ok());
        assert!(pruefe_art(&Art::Moeglichkeiten { vorrat: 2, laenge_von: 1, laenge_bis: 63 }).is_err());
    }

    #[test]
    fn moeglichkeiten_texte_je_vorrat() {
        let (bit, l) = erzeuge(&Art::Moeglichkeiten { vorrat: 2, laenge_von: 8, laenge_bis: 8 }, 1);
        assert_eq!(bit.text, "Wie viele verschiedene Werte können 8 Bit darstellen?");
        assert_eq!(l, 256);
        let (pin, l) = erzeuge(&Art::Moeglichkeiten { vorrat: 10, laenge_von: 4, laenge_bis: 4 }, 1);
        assert_eq!(pin.text, "Wie viele verschiedene PINs mit 4 Stellen (Ziffern 0–9) gibt es?");
        assert_eq!(l, 10_000);
        let (pw, _) = erzeuge(&Art::Moeglichkeiten { vorrat: 26, laenge_von: 5, laenge_bis: 5 }, 1);
        assert_eq!(pw.text, "Wie viele verschiedene Passwörter aus 5 Kleinbuchstaben (a–z) gibt es?");
    }

    #[test]
    fn pruefe_art_lehnt_unsinn_ab() {
        assert!(pruefe_art(&Art::BinaerZuDezimal { bits: 1 }).is_err());
        assert!(pruefe_art(&Art::BinaerZuDezimal { bits: 17 }).is_err());
        assert!(pruefe_art(&Art::HexZuDezimal { stellen: 0 }).is_err());
        assert!(pruefe_art(&Art::HexZuDezimal { stellen: 5 }).is_err());
        assert!(pruefe_art(&Art::SubnetzGeraete { praefix_von: 7, praefix_bis: 20 }).is_err());
        assert!(pruefe_art(&Art::SubnetzGeraete { praefix_von: 8, praefix_bis: 31 }).is_err());
        assert!(pruefe_art(&Art::SubnetzGeraete { praefix_von: 20, praefix_bis: 10 }).is_err());
        assert!(pruefe_art(&Art::SubnetzAnzahl { praefix_von: 8, praefix_bis: 30 }).is_err());
        assert!(pruefe_art(&Art::SubnetzAnzahl { praefix_von: 8, praefix_bis: 29 }).is_ok());
        assert!(pruefe_art(&Art::Moeglichkeiten { vorrat: 10, laenge_von: 0, laenge_bis: 4 }).is_err());
        assert!(pruefe_art(&Art::Moeglichkeiten { vorrat: 10, laenge_von: 5, laenge_bis: 4 }).is_err());
    }

    #[test]
    fn erklaerung_enthaelt_loesung() {
        let arten = [
            Art::BinaerZuDezimal { bits: 8 },
            Art::BinaerZuDezimal { bits: 16 },
            Art::HexZuDezimal { stellen: 1 },
            Art::HexZuDezimal { stellen: 4 },
            Art::SubnetzGeraete { praefix_von: 8, praefix_bis: 30 },
            Art::SubnetzAnzahl { praefix_von: 8, praefix_bis: 29 },
            Art::Moeglichkeiten { vorrat: 2, laenge_von: 4, laenge_bis: 10 },
            Art::Moeglichkeiten { vorrat: 10, laenge_von: 3, laenge_bis: 6 },
            Art::Moeglichkeiten { vorrat: 26, laenge_von: 4, laenge_bis: 12 },
        ];
        for art in &arten {
            for seed in seeds() {
                let (f, loesung) = erzeuge(art, seed);
                let erwartet = mit_tausenderpunkten(loesung as u64);
                assert!(f.erklaerung.contains(&erwartet), "{:?}: {} / {}", art, f.text, f.erklaerung);
            }
        }
    }

    /// Alle Zahlen in einem Text (zusammenhängende Ziffernfolgen).
    fn zahlen_in(text: &str) -> Vec<u64> {
        text.split(|z: char| !z.is_ascii_digit()).filter(|t| !t.is_empty()).map(|t| t.parse().unwrap()).collect()
    }

    #[test]
    fn erklaerung_passt_zur_frage_binaer() {
        for bits in [2u32, 4, 8, 16] {
            for seed in seeds() {
                let (f, loesung) = erzeuge(&Art::BinaerZuDezimal { bits }, seed);
                let gesetzt = i64::from_str_radix(&nach(&f.text, "Binärzahl "), 2).unwrap() as u64;
                let summanden = f.erklaerung.split("Stellenwerte ").nth(1).unwrap().split(" = ").next().unwrap();
                let werte: Vec<u64> = summanden.split(" + ").map(|t| t.replace('.', "").parse().unwrap()).collect();
                assert!(werte.iter().all(|w| w.is_power_of_two() && gesetzt & w != 0), "{} / {}", f.text, f.erklaerung);
                assert_eq!(werte.len() as u32, gesetzt.count_ones(), "{}", f.erklaerung);
                assert_eq!(werte.iter().sum::<u64>(), loesung as u64, "{}", f.erklaerung);
            }
        }
    }

    #[test]
    fn erklaerung_passt_zur_frage_hex() {
        for stellen in 2u32..=4 {
            for seed in seeds() {
                let (f, _) = erzeuge(&Art::HexZuDezimal { stellen }, seed);
                let ziffern = nach(&f.text, "0x");
                let summanden = f.erklaerung.split(" = ").next().unwrap();
                let erwartet: Vec<String> = ziffern
                    .chars()
                    .enumerate()
                    .map(|(i, z)| {
                        let d = z.to_digit(16).unwrap();
                        match stellen - 1 - i as u32 {
                            0 => d.to_string(),
                            1 => format!("{d} · 16"),
                            e => format!("{d} · {}", hoch(16, e)),
                        }
                    })
                    .collect();
                assert_eq!(summanden, erwartet.join(" + "), "{}", f.text);
            }
        }
    }

    #[test]
    fn erklaerung_passt_zur_frage_subnetz() {
        for seed in seeds() {
            let (f, _) = erzeuge(&Art::SubnetzGeraete { praefix_von: 8, praefix_bis: 30 }, seed);
            let p = zahlen_in(&f.text)[0];
            let z = zahlen_in(&f.erklaerung);
            assert_eq!((z[0], z[1], z[2]), (32, p, 32 - p), "{} / {}", f.text, f.erklaerung);

            let (f, _) = erzeuge(&Art::SubnetzAnzahl { praefix_von: 8, praefix_bis: 29 }, seed);
            let zt = zahlen_in(&f.text); // Text: /b-Netze in ein /a-Netz
            let (b, a) = (zt[0], zt[1]);
            let z = zahlen_in(&f.erklaerung);
            assert_eq!((z[0], z[1], z[2], z[3]), (b, b, a, b - a), "{} / {}", f.text, f.erklaerung);
        }
    }

    #[test]
    fn hinweis_steht_am_ende_der_erklaerung() {
        let mut v = vorlage(Art::Moeglichkeiten { vorrat: 10, laenge_von: 4, laenge_bis: 4 });
        v.erklaerung = "Das ist wenig.".into();
        let f = konkretisiere(&v, 1);
        assert_eq!(f.erklaerung, "10 Möglichkeiten pro Stelle, 4 Stellen: 10⁴ = 10.000. Das ist wenig.");
    }

    #[test]
    fn erklaerung_beispiele() {
        let (f, l) = erzeuge(&Art::SubnetzGeraete { praefix_von: 8, praefix_bis: 8 }, 1);
        assert_eq!(l, 16_777_214);
        assert_eq!(
            f.erklaerung,
            "32 − 8 = 24 Bit für Geräte: 2²⁴ = 16.777.216, minus Netz- und Broadcast-Adresse = 16.777.214."
        );
        let (f, _) = erzeuge(&Art::Moeglichkeiten { vorrat: 10, laenge_von: 4, laenge_bis: 4 }, 1);
        assert_eq!(f.erklaerung, "10 Möglichkeiten pro Stelle, 4 Stellen: 10⁴ = 10.000.");
        let (f, _) = erzeuge(&Art::HexZuDezimal { stellen: 2 }, 1);
        assert!(f.erklaerung.contains(" · 16 + "), "{}", f.erklaerung);
    }

    #[test]
    fn konkretisiere_deterministisch() {
        let v = vorlage(Art::BinaerZuDezimal { bits: 8 });
        for seed in [1u64, 2, 99, 12345] {
            assert_eq!(konkretisiere(&v, seed), konkretisiere(&v, seed));
        }
        let texte: std::collections::HashSet<String> =
            (1..=50u64).map(|s| konkretisiere(&v, s).text).collect();
        assert!(texte.len() >= 10, "nur {} verschiedene Texte", texte.len());
    }

    #[test]
    fn konkretisiere_behaelt_kennung_und_demo() {
        let v = vorlage(Art::BinaerZuDezimal { bits: 4 });
        let f = konkretisiere(&v, 7);
        assert_eq!((f.id.as_str(), f.thema, f.grad), ("v", Thema::Computer, Grad::Basic));
        assert_eq!(f.demo.as_deref(), Some("bit-schalter"));
        assert!(matches!(f.aufgabe, Aufgabe::Zahl { .. }));
    }

    #[test]
    fn konkretisiere_laesst_andere_typen_unveraendert() {
        let mut f = vorlage(Art::BinaerZuDezimal { bits: 4 });
        f.aufgabe = Aufgabe::Zahl { loesung: 5, einheit: None };
        f.text = "Wie viel?".into();
        f.erklaerung = "So.".into();
        assert_eq!(konkretisiere(&f, 3), f);
        f.aufgabe = Aufgabe::Auswahl { optionen: vec!["a".into(), "b".into(), "c".into(), "d".into()], richtig: 1 };
        assert_eq!(konkretisiere(&f, 3), f);
    }

    #[test]
    fn beschreibung_nennt_die_art() {
        assert_eq!(Art::BinaerZuDezimal { bits: 4 }.beschreibung(), "Rechenfrage: Binär → Dezimal, 4 Bit");
    }
}
