//! Eine Lernrunde: welche Fragen drankommen und in welcher Reihenfolge.

use std::collections::VecDeque;

use crate::frage::Frage;
use crate::freischaltung::offene_stufe;
use crate::lernstand::Lernstand;

/// So viele Fragen hat eine Runde höchstens.
pub const RUNDENLAENGE: usize = 10;

/// Nach so vielen anderen Fragen kommt eine falsch beantwortete noch einmal.
const ABSTAND_WIEDERHOLUNG: usize = 3;

/// Wählt die Fragen für eine neue Runde aus (als ids):
/// 1. fällige Wiederholungen, die älteste Fälligkeit zuerst,
/// 2. dann neue Fragen aus offenen Stufen, die niedrigste Stufe zuerst.
pub fn stelle_runde_zusammen(fragen: &[Frage], stand: &Lernstand, heute: u32) -> Vec<String> {
    let offen = offene_stufe(fragen, stand);
    let erlaubt = || fragen.iter().filter(move |frage| frage.stufe <= offen);

    // Fällig: hat einen Eintrag, und der Tag ist erreicht.
    let mut faellige: Vec<(u32, &str)> = erlaubt()
        .filter_map(|frage| {
            let eintrag = stand.eintraege.get(&frage.id)?; // `?` bei Option: kein Eintrag → überspringen
            (eintrag.faellig <= heute).then_some((eintrag.faellig, frage.id.as_str()))
        })
        .collect();
    // Tupel werden Feld für Feld sortiert: erst nach Tag, bei Gleichstand nach id.
    faellige.sort();

    // Neu: noch kein Eintrag. `sort_by_key` ist stabil: Innerhalb einer Stufe
    // bleibt die Reihenfolge aus der Datei erhalten.
    let mut neue: Vec<&Frage> = erlaubt().filter(|frage| !stand.eintraege.contains_key(&frage.id)).collect();
    neue.sort_by_key(|frage| frage.stufe);

    faellige
        .into_iter()
        .map(|(_, id)| id)
        .chain(neue.into_iter().map(|frage| frage.id.as_str()))
        .take(RUNDENLAENGE)
        .map(String::from)
        .collect()
}

/// Der nächste Tag, an dem etwas fällig wird. `None`, wenn es keinen gibt.
/// Gedacht für die Meldung „Für heute geschafft“, wenn eine Runde leer bleibt.
/// Einträge zu Fragen, die es nicht mehr gibt, zählen nicht.
pub fn naechste_faelligkeit(stand: &Lernstand, fragen: &[Frage]) -> Option<u32> {
    fragen.iter().filter_map(|frage| stand.eintraege.get(&frage.id)).map(|eintrag| eintrag.faellig).min()
}

/// Ein Platz in der Warteschlange einer Runde.
#[derive(Debug, Clone, PartialEq)]
pub struct Posten {
    pub frage_id: String,
    /// `true` = die Übungs-Wiederholung einer eben falsch beantworteten Frage.
    pub ist_wiederholung: bool,
}

/// Eine laufende Runde. Die Felder sind privat (kein `pub`): Von außen geht
/// es nur über die Methoden, so kann die Warteschlange nicht durcheinandergeraten.
#[derive(Debug, Clone)]
pub struct Runde {
    warteschlange: VecDeque<Posten>,
    /// Erstversuche: (id, richtig)
    ergebnisse: Vec<(String, bool)>,
}

impl Runde {
    pub fn neu(ids: Vec<String>) -> Self {
        let warteschlange =
            ids.into_iter().map(|frage_id| Posten { frage_id, ist_wiederholung: false }).collect();
        Runde { warteschlange, ergebnisse: Vec::new() }
    }

    /// Die Frage, die gerade dran ist. `None` = Runde vorbei.
    pub fn aktuell(&self) -> Option<&Posten> {
        self.warteschlange.front()
    }

    /// Beantwortet die aktuelle Frage und geht weiter.
    /// Gibt `true` zurück, wenn die Antwort in den Lernstand eingetragen werden soll.
    /// Das gilt nur für Erstversuche, Wiederholungen sind reine Übung.
    pub fn beantworte(&mut self, richtig: bool) -> bool {
        let Some(posten) = self.warteschlange.pop_front() else {
            return false; // Runde schon vorbei
        };
        if posten.ist_wiederholung {
            return false; // Übung: zählt nicht, und es gibt keine zweite Wiederholung
        }
        if !richtig {
            // Nach 3 anderen Fragen noch einmal, oder am Ende, wenn weniger übrig sind.
            let stelle = ABSTAND_WIEDERHOLUNG.min(self.warteschlange.len());
            let wiederholung = Posten { frage_id: posten.frage_id.clone(), ist_wiederholung: true };
            self.warteschlange.insert(stelle, wiederholung);
        }
        self.ergebnisse.push((posten.frage_id, richtig));
        true
    }

    /// (richtig, gesamt, ids der falschen), nur aus den Erstversuchen.
    pub fn zusammenfassung(&self) -> (usize, usize, Vec<String>) {
        let richtig = self.ergebnisse.iter().filter(|(_, ok)| *ok).count();
        let falsche = self.ergebnisse.iter().filter(|(_, ok)| !ok).map(|(id, _)| id.clone()).collect();
        (richtig, self.ergebnisse.len(), falsche)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lernstand::Lernstand;
    use crate::testhilfe::{fragen, setze};

    fn ids(liste: &[&str]) -> Vec<String> {
        liste.iter().map(|s| s.to_string()).collect()
    }

    /// Spielt eine Runde durch. `falsch` sind die ids, deren *Erstversuch* falsch ist,
    /// `falsch_wdh` die, deren Wiederholung ebenfalls falsch ist.
    /// Gibt die Reihenfolge der gezeigten Posten zurück, Wiederholungen mit "'".
    fn spiele(runde: &mut Runde, falsch: &[&str], falsch_wdh: &[&str]) -> Vec<String> {
        let mut gezeigt = Vec::new();
        while let Some(posten) = runde.aktuell() {
            let id = posten.frage_id.clone();
            let wdh = posten.ist_wiederholung;
            gezeigt.push(if wdh { format!("{id}'") } else { id.clone() });
            let richtig = if wdh { !falsch_wdh.contains(&id.as_str()) } else { !falsch.contains(&id.as_str()) };
            let zaehlt = runde.beantworte(richtig);
            assert_eq!(zaehlt, !wdh, "nur Erstversuche zählen für den Lernstand");
            assert!(gezeigt.len() < 50, "Runde endet nicht");
        }
        gezeigt
    }

    #[test]
    fn runde_faellige_zuerst_aelteste_zuerst() {
        let alle = fragen("a", 1, 5);
        let mut stand = Lernstand::leer();
        setze(&mut stand, "a3", 1, 5);
        setze(&mut stand, "a4", 1, 3);
        setze(&mut stand, "a2", 1, 50); // noch nicht fällig
        assert_eq!(stelle_runde_zusammen(&alle, &stand, 10), ids(&["a4", "a3", "a0", "a1"]));
    }

    #[test]
    fn runde_hoechstens_zehn() {
        let alle = fragen("a", 1, 15);
        let mut stand = Lernstand::leer();
        for i in 0..15 {
            setze(&mut stand, &format!("a{i}"), 1, 100 - i as u32);
        }
        let runde = stelle_runde_zusammen(&alle, &stand, 200);
        assert_eq!(runde.len(), 10);
        assert_eq!(runde[0], "a14", "älteste Fälligkeit zuerst");
        assert!(!runde.contains(&"a0".to_string()), "die 5 jüngsten bleiben für später");
    }

    #[test]
    fn runde_neue_niedrigste_stufe_zuerst() {
        let mut alle = fragen("a", 1, 10);
        alle.extend(fragen("b", 2, 3));
        let mut stand = Lernstand::leer();
        for i in 0..8 {
            setze(&mut stand, &format!("a{i}"), 2, 99); // Stufe 2 offen, a8 und a9 ungesehen
        }
        let runde = stelle_runde_zusammen(&alle, &stand, 10);
        assert_eq!(runde, ids(&["a8", "a9", "b0", "b1", "b2"]));
    }

    #[test]
    fn runde_nur_freigeschaltete() {
        let mut alle = fragen("a", 1, 2);
        alle.extend(fragen("b", 2, 2));
        let runde = stelle_runde_zusammen(&alle, &Lernstand::leer(), 10);
        assert_eq!(runde, ids(&["a0", "a1"]));
    }

    #[test]
    fn runde_ignoriert_unbekannte_ids() {
        let alle = fragen("a", 1, 1);
        let mut stand = Lernstand::leer();
        setze(&mut stand, "geloescht", 1, 1);
        assert_eq!(stelle_runde_zusammen(&alle, &stand, 10), ids(&["a0"]));
    }

    #[test]
    fn runde_leer_wenn_nichts_da() {
        let alle = fragen("a", 1, 2);
        let mut stand = Lernstand::leer();
        setze(&mut stand, "a0", 1, 15);
        setze(&mut stand, "a1", 2, 12);
        setze(&mut stand, "geloescht", 1, 11);
        assert!(stelle_runde_zusammen(&alle, &stand, 10).is_empty());
        assert_eq!(naechste_faelligkeit(&stand, &alle), Some(12));
        assert_eq!(naechste_faelligkeit(&Lernstand::leer(), &alle), None);
    }

    #[test]
    fn falsch_kommt_nach_drei_wieder() {
        let mut runde = Runde::neu(ids(&["A", "B", "C", "D", "E", "F"]));
        let gezeigt = spiele(&mut runde, &["A"], &[]);
        assert_eq!(gezeigt, ids(&["A", "B", "C", "D", "A'", "E", "F"]));
    }

    #[test]
    fn wiederholung_bei_kurzer_runde_ans_ende() {
        let mut runde = Runde::neu(ids(&["A", "B"]));
        assert_eq!(spiele(&mut runde, &["A"], &[]), ids(&["A", "B", "A'"]));
        let mut einzeln = Runde::neu(ids(&["A"]));
        assert_eq!(spiele(&mut einzeln, &["A"], &[]), ids(&["A", "A'"]));
    }

    #[test]
    fn nur_eine_wiederholung() {
        let mut runde = Runde::neu(ids(&["A", "B"]));
        assert_eq!(spiele(&mut runde, &["A"], &["A"]), ids(&["A", "B", "A'"]));
    }

    #[test]
    fn zusammenfassung_nur_erstversuche() {
        let mut runde = Runde::neu(ids(&["A", "B"]));
        spiele(&mut runde, &["A"], &[]);
        assert_eq!(runde.zusammenfassung(), (1, 2, ids(&["A"])));
    }

    #[test]
    fn leere_runde() {
        let mut runde = Runde::neu(vec![]);
        assert!(runde.aktuell().is_none());
        assert!(!runde.beantworte(true));
        assert_eq!(runde.zusammenfassung(), (0, 0, vec![]));
    }
}
