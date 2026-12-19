//! Welche Stufen offen sind und wie weit eine Stufe gelernt ist.

use crate::frage::Frage;
use crate::lernstand::Lernstand;

/// Wie viele Fragen einer Stufe mindestens in Fach 2 liegen, und wie viele es insgesamt gibt.
/// Fach 2 heißt: an zwei verschiedenen Tagen richtig beantwortet.
pub fn fortschritt(fragen: &[Frage], stand: &Lernstand, stufe: u8) -> (usize, usize) {
    let in_stufe: Vec<&Frage> = fragen.iter().filter(|frage| frage.stufe == stufe).collect();
    let gelernt = in_stufe
        .iter()
        // `is_some_and`: Gibt es einen Eintrag, *und* erfüllt er die Bedingung?
        .filter(|frage| stand.eintraege.get(&frage.id).is_some_and(|eintrag| eintrag.fach >= 2))
        .count();
    (gelernt, in_stufe.len())
}

/// Die höchste offene Stufe. Stufe 1 ist immer offen. Stufe n+1 öffnet sich bei
/// 80 % von Stufe n in Fach ≥ 2, sofern Stufe n+1 überhaupt Fragen hat.
///
/// Einmal offen bleibt offen: Hat eine Frage einer Stufe schon einen Eintrag,
/// war die Stufe offen. Sie schließt sich nicht wieder, wenn darunter etwas
/// zurück in Fach 1 rutscht.
pub fn offene_stufe(fragen: &[Frage], stand: &Lernstand) -> u8 {
    let mut offen = 1;
    loop {
        let (gelernt, gesamt) = fortschritt(fragen, stand, offen);
        let naechste_hat_fragen = fragen.iter().any(|frage| frage.stufe == offen + 1);
        // 80 % ohne Kommazahlen: gelernt/gesamt ≥ 4/5  ⇔  5·gelernt ≥ 4·gesamt
        if gesamt > 0 && 5 * gelernt >= 4 * gesamt && naechste_hat_fragen {
            offen += 1;
        } else {
            break;
        }
    }
    let schon_geuebt = fragen
        .iter()
        .filter(|frage| stand.eintraege.contains_key(&frage.id))
        .map(|frage| frage.stufe)
        .max()
        .unwrap_or(1);
    offen.max(schon_geuebt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lernstand::Lernstand;
    use crate::testhilfe::{fragen, setze};

    fn zwei_stufen() -> Vec<crate::frage::Frage> {
        let mut alle = fragen("a", 1, 10);
        alle.extend(fragen("b", 2, 5));
        alle
    }

    #[test]
    fn stufe_eins_immer_offen() {
        assert_eq!(offene_stufe(&zwei_stufen(), &Lernstand::leer()), 1);
    }

    #[test]
    fn freischaltung_bei_80_prozent() {
        let alle = zwei_stufen();
        let mut stand = Lernstand::leer();
        for i in 0..7 {
            setze(&mut stand, &format!("a{i}"), 2, 99);
        }
        assert_eq!(offene_stufe(&alle, &stand), 1, "7 von 10 reicht nicht");
        setze(&mut stand, "a7", 2, 99);
        assert_eq!(offene_stufe(&alle, &stand), 2, "8 von 10 reicht");
        assert_eq!(fortschritt(&alle, &stand, 1), (8, 10));
    }

    #[test]
    fn fach_eins_zaehlt_nicht() {
        let alle = zwei_stufen();
        let mut stand = Lernstand::leer();
        for i in 0..8 {
            setze(&mut stand, &format!("a{i}"), 1, 99);
        }
        assert_eq!(offene_stufe(&alle, &stand), 1);
        assert_eq!(fortschritt(&alle, &stand, 1), (0, 10));
    }

    #[test]
    fn keine_freischaltung_ohne_fragen() {
        let alle = fragen("a", 1, 10);
        let mut stand = Lernstand::leer();
        for i in 0..10 {
            setze(&mut stand, &format!("a{i}"), 5, 99);
        }
        assert_eq!(offene_stufe(&alle, &stand), 1);
    }

    #[test]
    fn freischaltung_bleibt_offen() {
        // Stufe 2 wurde schon geübt (b0 hat einen Eintrag), aber Stufe 1 ist
        // inzwischen unter 80 % gefallen. Stufe 2 bleibt trotzdem offen.
        let alle = zwei_stufen();
        let mut stand = Lernstand::leer();
        setze(&mut stand, "b0", 1, 99);
        assert_eq!(offene_stufe(&alle, &stand), 2);
    }
}
