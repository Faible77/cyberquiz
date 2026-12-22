//! Welche Felder des Rasters offen sind und wie weit ein Feld gelernt ist.

use crate::frage::Frage;
use crate::lernstand::Lernstand;
use crate::raster::{Grad, Thema};

/// Wie viele Fragen eines Feldes mindestens in Fach 2 liegen, und wie viele es insgesamt gibt.
/// Fach 2 heißt: an zwei verschiedenen Tagen richtig beantwortet.
pub fn fortschritt(fragen: &[Frage], stand: &Lernstand, thema: Thema, grad: Grad) -> (usize, usize) {
    let im_feld: Vec<&Frage> = fragen.iter().filter(|frage| frage.thema == thema && frage.grad == grad).collect();
    let gelernt = im_feld
        .iter()
        // `is_some_and`: Gibt es einen Eintrag, *und* erfüllt er die Bedingung?
        .filter(|frage| stand.eintraege.get(&frage.id).is_some_and(|eintrag| eintrag.fach >= 2))
        .count();
    (gelernt, im_feld.len())
}

/// Ist das Feld offen? Basic ist immer offen. Advanced und Expert brauchen Fragen im eigenen
/// Feld und entweder einen schon vorhandenen Lernstand-Eintrag (einmal offen, bleibt offen)
/// oder 80 % in Fach 2 im Grad davor, im selben Thema. Der Grad davor muss selbst offen sein
/// (die Funktion ruft sich dafür mit `vorher()` selbst auf, Expert prüft so die ganze Kette).
pub fn ist_offen(fragen: &[Frage], stand: &Lernstand, thema: Thema, grad: Grad) -> bool {
    let Some(vorher) = grad.vorher() else {
        return true; // Basic hat keinen Grad davor
    };
    let im_feld: Vec<&Frage> = fragen.iter().filter(|frage| frage.thema == thema && frage.grad == grad).collect();
    if im_feld.is_empty() {
        return false;
    }
    if im_feld.iter().any(|frage| stand.eintraege.contains_key(&frage.id)) {
        return true;
    }
    let (gelernt, gesamt) = fortschritt(fragen, stand, thema, vorher);
    // 80 % ohne Kommazahlen: 5 * gelernt >= 4 * gesamt
    gesamt > 0 && 5 * gelernt >= 4 * gesamt && ist_offen(fragen, stand, thema, vorher)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lernstand::Lernstand;
    use crate::testhilfe::{fragen, setze};

    #[test]
    fn fortschritt_zaehlt_fach_zwei_im_feld() {
        let mut alle = fragen("a", Thema::Computer, Grad::Basic, 10);
        alle.extend(fragen("b", Thema::Netzwerk, Grad::Basic, 5));
        let mut stand = Lernstand::leer();
        for i in 0..8 {
            setze(&mut stand, &format!("a{i}"), 2, 99);
        }
        setze(&mut stand, "b0", 2, 99);
        assert_eq!(fortschritt(&alle, &stand, Thema::Computer, Grad::Basic), (8, 10));
        assert_eq!(fortschritt(&alle, &stand, Thema::Netzwerk, Grad::Basic), (1, 5));
        assert_eq!(fortschritt(&alle, &stand, Thema::Computer, Grad::Advanced), (0, 0));
    }

    #[test]
    fn fach_eins_zaehlt_nicht() {
        let alle = fragen("a", Thema::Computer, Grad::Basic, 10);
        let mut stand = Lernstand::leer();
        for i in 0..8 {
            setze(&mut stand, &format!("a{i}"), 1, 99);
        }
        assert_eq!(fortschritt(&alle, &stand, Thema::Computer, Grad::Basic), (0, 10));
    }

    #[test]
    fn basic_immer_offen() {
        let stand = Lernstand::leer();
        for thema in Thema::ALLE {
            assert!(ist_offen(&[], &stand, thema, Grad::Basic));
            assert!(!ist_offen(&[], &stand, thema, Grad::Advanced));
        }
    }

    #[test]
    fn advanced_bei_80_prozent_im_selben_thema() {
        let mut alle = fragen("a", Thema::Computer, Grad::Basic, 10);
        alle.extend(fragen("v", Thema::Computer, Grad::Advanced, 5));
        alle.extend(fragen("n", Thema::Netzwerk, Grad::Advanced, 5));
        let mut stand = Lernstand::leer();
        for i in 0..7 {
            setze(&mut stand, &format!("a{i}"), 2, 99);
        }
        assert!(!ist_offen(&alle, &stand, Thema::Computer, Grad::Advanced));
        setze(&mut stand, "a7", 2, 99);
        assert!(ist_offen(&alle, &stand, Thema::Computer, Grad::Advanced));
        assert!(!ist_offen(&alle, &stand, Thema::Netzwerk, Grad::Advanced));
    }

    #[test]
    fn expert_braucht_advanced() {
        let mut alle = fragen("a", Thema::Computer, Grad::Basic, 10);
        alle.extend(fragen("v", Thema::Computer, Grad::Advanced, 5));
        alle.extend(fragen("x", Thema::Computer, Grad::Expert, 5));
        let mut stand = Lernstand::leer();
        for i in 0..10 {
            setze(&mut stand, &format!("a{i}"), 2, 99);
        }
        assert!(!ist_offen(&alle, &stand, Thema::Computer, Grad::Expert));
        for i in 0..4 {
            setze(&mut stand, &format!("v{i}"), 2, 99);
        }
        assert!(ist_offen(&alle, &stand, Thema::Computer, Grad::Expert));
    }

    #[test]
    fn kein_grad_ohne_fragen() {
        let alle = fragen("a", Thema::Computer, Grad::Basic, 10);
        let mut stand = Lernstand::leer();
        for i in 0..10 {
            setze(&mut stand, &format!("a{i}"), 2, 99);
        }
        assert!(!ist_offen(&alle, &stand, Thema::Computer, Grad::Advanced));
        assert!(!ist_offen(&alle, &stand, Thema::Computer, Grad::Expert));
    }

    #[test]
    fn einmal_offen_bleibt_offen() {
        let mut alle = fragen("a", Thema::Computer, Grad::Basic, 10);
        alle.extend(fragen("v", Thema::Computer, Grad::Advanced, 5));
        let mut stand = Lernstand::leer();
        assert!(!ist_offen(&alle, &stand, Thema::Computer, Grad::Advanced));
        setze(&mut stand, "v0", 1, 99);
        assert!(ist_offen(&alle, &stand, Thema::Computer, Grad::Advanced));
    }

    #[test]
    fn alter_lernstand_oeffnet_nichts_falsches() {
        let alle = crate::fragen::alle_fragen();
        let mut stand = Lernstand::leer();
        // Ein alter Lernstand aus Etappe 1 kennt nur die 30 alten ids.
        for id in crate::testhilfe::ALTE_IDS {
            setze(&mut stand, id, 2, 99);
        }
        for thema in Thema::ALLE {
            assert!(ist_offen(&alle, &stand, thema, Grad::Basic));
            assert!(!ist_offen(&alle, &stand, thema, Grad::Advanced));
            assert!(!ist_offen(&alle, &stand, thema, Grad::Expert));
        }
        assert_eq!(fortschritt(&alle, &stand, Thema::Computer, Grad::Basic).0, 11);
    }
}
