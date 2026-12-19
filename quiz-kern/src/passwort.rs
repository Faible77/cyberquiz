//! Rechnungen für den Passwort-Rechner: Wie lange dauert es, alle Möglichkeiten durchzuprobieren?
//!
//! Gerechnet wird mit `f64` (Kommazahlen), weil die Werte riesig werden:
//! 94 hoch 20 passt in keine normale Ganzzahl mehr.

/// Zeichenvorräte: Beschreibung und Anzahl verschiedener Zeichen.
/// 94 = alle druckbaren ASCII-Zeichen ohne Leerzeichen.
pub const ZEICHENVORRAT: [(&str, u32); 5] = [
    ("nur Ziffern", 10),
    ("Kleinbuchstaben", 26),
    ("Groß- und Kleinbuchstaben", 52),
    ("Buchstaben und Ziffern", 62),
    ("mit Sonderzeichen", 94),
];

/// Angenommene Rateversuche pro Sekunde. Das sind Größenordnungen, keine Messwerte.
pub const RATEN: [(&str, f64); 2] = [
    ("Online-Login mit Bremse", 1_000.0),
    ("offline, schneller Hash auf Grafikkarten (Größenordnung)", 10_000_000_000.0),
];

const SEKUNDEN_PRO_JAHR: f64 = 365.25 * 86_400.0;
/// Alter des Universums, rund 13,8 Milliarden Jahre, in Sekunden.
const UNIVERSUM_SEKUNDEN: f64 = 13.8e9 * SEKUNDEN_PRO_JAHR;

/// Anzahl möglicher Passwörter: Zeichenvorrat hoch Länge.
pub fn kombinationen(laenge: u32, vorrat: u32) -> f64 {
    f64::from(vorrat).powf(f64::from(laenge))
}

/// Sekunden, um *alle* Möglichkeiten durchzuprobieren (schlimmster Fall).
pub fn dauer_sekunden(kombinationen: f64, pro_sekunde: f64) -> f64 {
    kombinationen / pro_sekunde
}

/// Eine Dauer in Worten, z. B. "7 Tage" oder "über eine Million Jahre".
pub fn lesbare_dauer(sekunden: f64) -> String {
    let jahre = sekunden / SEKUNDEN_PRO_JAHR;
    if sekunden > UNIVERSUM_SEKUNDEN {
        return "länger als das Universum alt ist".into();
    }
    if jahre >= 1e9 {
        return "über eine Milliarde Jahre".into();
    }
    if jahre >= 1e6 {
        return "über eine Million Jahre".into();
    }
    if sekunden < 1.0 {
        return "unter einer Sekunde".into();
    }
    // (Wert, Einzahl, Mehrzahl): die passende Einheit für die Größenordnung
    let (wert, einzahl, mehrzahl) = if sekunden < 60.0 {
        (sekunden, "Sekunde", "Sekunden")
    } else if sekunden < 3_600.0 {
        (sekunden / 60.0, "Minute", "Minuten")
    } else if sekunden < 86_400.0 {
        (sekunden / 3_600.0, "Stunde", "Stunden")
    } else if sekunden < SEKUNDEN_PRO_JAHR {
        (sekunden / 86_400.0, "Tag", "Tage")
    } else {
        (jahre, "Jahr", "Jahre")
    };
    let gerundet = wert.round() as u64;
    let einheit = if gerundet == 1 { einzahl } else { mehrzahl };
    format!("{} {einheit}", mit_tausenderpunkten(gerundet))
}

/// 31688 → "31.688", wie man im Deutschen große Zahlen schreibt.
pub fn mit_tausenderpunkten(zahl: u64) -> String {
    let ziffern = zahl.to_string();
    let mut ergebnis = String::new();
    for (i, ziffer) in ziffern.chars().enumerate() {
        if i > 0 && (ziffern.len() - i) % 3 == 0 {
            ergebnis.push('.');
        }
        ergebnis.push(ziffer);
    }
    ergebnis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kombinationen_klein() {
        assert_eq!(kombinationen(4, 10), 10_000.0);
        assert_eq!(kombinationen(1, 26), 26.0);
    }

    #[test]
    fn dauer_ist_kombinationen_durch_rate() {
        assert_eq!(dauer_sekunden(10_000.0, 1_000.0), 10.0);
    }

    #[test]
    fn lesbare_dauer_stufen() {
        assert_eq!(lesbare_dauer(0.5), "unter einer Sekunde");
        assert_eq!(lesbare_dauer(1.0), "1 Sekunde");
        assert_eq!(lesbare_dauer(10.0), "10 Sekunden");
        assert_eq!(lesbare_dauer(90.0), "2 Minuten");
        assert_eq!(lesbare_dauer(3600.0), "1 Stunde");
        assert_eq!(lesbare_dauer(86_400.0), "1 Tag");
        assert_eq!(lesbare_dauer(609_600.0), "7 Tage");
        assert_eq!(lesbare_dauer(3.2e7), "1 Jahr");
        assert_eq!(lesbare_dauer(1e12), "31.688 Jahre");
        assert_eq!(lesbare_dauer(1e14), "über eine Million Jahre");
        assert_eq!(lesbare_dauer(1e17), "über eine Milliarde Jahre");
        assert_eq!(lesbare_dauer(1e20), "länger als das Universum alt ist");
    }

    #[test]
    fn beispiel_acht_zeichen_offline() {
        // 94^8 Möglichkeiten bei 10 Milliarden Versuchen pro Sekunde: gut eine Woche
        let sekunden = dauer_sekunden(kombinationen(8, 94), RATEN[1].1);
        assert_eq!(lesbare_dauer(sekunden), "7 Tage");
    }
}
