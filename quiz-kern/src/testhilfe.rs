//! Hilfsfunktionen nur für Tests: kleine Fragen und Lernstände bauen.

use crate::frage::{Aufgabe, Frage};
use crate::kasten::Eintrag;
use crate::lernstand::Lernstand;
use crate::raster::{Grad, Thema};

pub fn frage(id: &str, thema: Thema, grad: Grad) -> Frage {
    Frage {
        id: id.into(),
        thema,
        grad,
        text: "?".into(),
        aufgabe: Aufgabe::Zahl { loesung: 1, einheit: None },
        erklaerung: "e".into(),
        demo: None,
    }
}

/// `n` Fragen im Feld `thema` / `grad` mit ids "<praefix>0", "<praefix>1", …
pub fn fragen(praefix: &str, thema: Thema, grad: Grad, n: usize) -> Vec<Frage> {
    (0..n).map(|i| frage(&format!("{praefix}{i}"), thema, grad)).collect()
}

pub fn setze(stand: &mut Lernstand, id: &str, fach: u8, faellig: u32) {
    stand.eintraege.insert(id.into(), Eintrag { fach, faellig });
}

/// Die 30 ids aus Etappe 1: Sie müssen bleiben, und ein alter Lernstand kennt nur sie.
pub const ALTE_IDS: [&str; 30] = [
        "s1-bit",
        "s1-byte-bits",
        "s1-byte-werte",
        "s1-binaer-1010",
        "s1-links-schieben",
        "s1-cpu",
        "s1-ram",
        "s1-speicherarten",
        "s1-betriebssystem",
        "s1-dateiendungen",
        "s1-einheiten",
        "s1-doppelte-endung",
        "s1-passwort-laenge",
        "s1-pin-moeglichkeiten",
        "s1-passwort-wiederverwenden",
        "s2-ip-adresse",
        "s2-ipv4-format",
        "s2-ipv4-bits",
        "s2-router",
        "s2-private-ip",
        "s2-url-teile",
        "s2-verbindungsarten",
        "s2-wlan-verschluesselung",
        "s2-domain-echt",
        "s2-https",
        "s2-phishing-merkmal",
        "s2-phishing-reaktion",
        "s2-updates",
        "s2-backup-321",
        "s2-backup-getrennt",
    ];
