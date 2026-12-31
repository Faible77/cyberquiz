//! Eine Lernrunde: welche Fragen drankommen und in welcher Reihenfolge.

use std::collections::{HashMap, VecDeque};

use crate::frage::Frage;
use crate::freischaltung::ist_offen;
use crate::lernstand::Lernstand;
use crate::mischen::mische;
use crate::raster::Thema;
use crate::zufall::ableiten;

/// So viele Fragen hat eine Runde höchstens.
pub const RUNDENLAENGE: usize = 10;

/// Nach so vielen anderen Fragen kommt eine falsch beantwortete noch einmal.
const ABSTAND_WIEDERHOLUNG: usize = 3;

/// So viele neue Fragen eines Themas kommen höchstens in eine Runde, solange
/// andere Themen noch neue Fragen haben.
pub const NEUE_PRO_THEMA: usize = 3;

/// So viele Wiederholungen kommen höchstens in eine Runde, solange es genug neue Fragen gibt.
/// Ohne diese Grenze verdrängen fällige Fragen alles Neue.
pub const WIEDERHOLUNGEN_PRO_RUNDE: usize = 5;

/// Wählt die Fragen für eine neue Runde aus (als ids):
/// 1. Nur Fragen aus offenen Feldern kommen infrage.
/// 2. Fällige Wiederholungen zuerst, die älteste Fälligkeit zuerst, bis zu `WIEDERHOLUNGEN_PRO_RUNDE`.
/// 3. Neue Fragen mit `ableiten(seed, 1)` mischen und der Reihe nach nehmen,
///    solange ihr Thema noch unter `NEUE_PRO_THEMA` liegt.
/// 4. Sind dann noch Plätze frei, erst mit den übrigen fälligen, dann mit den übrigen neuen
///    Fragen auffüllen (ohne Grenze), damit die Grenzen die Runde nie verkürzen.
/// 5. Die ganze Auswahl mit `ableiten(seed, 2)` mischen.
pub fn stelle_runde_zusammen(fragen: &[Frage], stand: &Lernstand, heute: u32, seed: u64) -> Vec<String> {
    let erlaubt = || fragen.iter().filter(|frage| ist_offen(fragen, stand, frage.thema, frage.grad));

    // Fällig: hat einen Eintrag, und der Tag ist erreicht.
    let mut faellige: Vec<(u32, &str)> = erlaubt()
        .filter_map(|frage| {
            let eintrag = stand.eintraege.get(&frage.id)?; // `?` bei Option: kein Eintrag → überspringen
            (eintrag.faellig <= heute).then_some((eintrag.faellig, frage.id.as_str()))
        })
        .collect();
    // Tupel werden Feld für Feld sortiert: erst nach Tag, bei Gleichstand nach id.
    faellige.sort();
    let mut faellige = faellige.into_iter().filter_map(|(_, id)| fragen.iter().find(|frage| frage.id == id));
    // `by_ref`: nur die ersten nehmen, der Rest bleibt für das Auffüllen unten übrig.
    let mut auswahl: Vec<&Frage> = faellige.by_ref().take(WIEDERHOLUNGEN_PRO_RUNDE).collect();

    // Neu: noch kein Eintrag, in zufälliger Reihenfolge.
    let mut neue: Vec<&Frage> = erlaubt().filter(|frage| !stand.eintraege.contains_key(&frage.id)).collect();
    mische(&mut neue, ableiten(seed, 1));

    let mut je_thema: HashMap<Thema, usize> = HashMap::new();
    let mut uebrig: Vec<&Frage> = Vec::new();
    for frage in neue {
        let zaehler = je_thema.entry(frage.thema).or_insert(0);
        if auswahl.len() < RUNDENLAENGE && *zaehler < NEUE_PRO_THEMA {
            *zaehler += 1;
            auswahl.push(frage);
        } else {
            uebrig.push(frage);
        }
    }
    // Auffüllen ohne Grenze, solange Platz ist: erst fällige, dann neue.
    let frei = RUNDENLAENGE.saturating_sub(auswahl.len());
    auswahl.extend(faellige.chain(uebrig).take(frei));

    mische(&mut auswahl, ableiten(seed, 2));
    auswahl.into_iter().map(|frage| frage.id.clone()).collect()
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
    /// Startwert für erzeugte Aufgaben: bleibt beim Neuzeichnen gleich, die Zahlen ändern sich nicht.
    pub seed: u64,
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
    /// Posten `i` bekommt den Startwert `ableiten(seed, i)`. Die Reihenfolge der ids bleibt.
    pub fn neu(ids: Vec<String>, seed: u64) -> Self {
        let warteschlange = ids
            .into_iter()
            .enumerate()
            .map(|(i, frage_id)| Posten { frage_id, ist_wiederholung: false, seed: ableiten(seed, i as u64) })
            .collect();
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
            // Neuer Startwert: Die Wiederholung zeigt neue Zahlen.
            let wiederholung = Posten {
                frage_id: posten.frage_id.clone(),
                ist_wiederholung: true,
                seed: ableiten(posten.seed, 1),
            };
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
    use crate::raster::{Grad, Thema};
    use crate::testhilfe::{fragen, setze};
    use crate::zufall::ableiten;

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

    fn menge(liste: &[String]) -> std::collections::HashSet<String> {
        liste.iter().cloned().collect()
    }

    /// 15 fällige Fragen f0 bis f14, f14 ist am längsten fällig.
    fn fuenfzehn_faellige() -> (Vec<Frage>, Lernstand) {
        let alle = fragen("f", Thema::Computer, Grad::Basic, 15);
        let mut stand = Lernstand::leer();
        for i in 0..15 {
            setze(&mut stand, &format!("f{i}"), 1, 100 - i as u32);
        }
        (alle, stand)
    }

    fn aelteste(n: usize) -> Vec<String> {
        (15 - n..15).map(|i| format!("f{i}")).collect()
    }

    #[test]
    fn neue_fragen_behalten_die_haelfte_der_plaetze() {
        let (mut alle, stand) = fuenfzehn_faellige();
        alle.extend(fragen("n", Thema::Netzwerk, Grad::Basic, 5));
        alle.extend(fragen("k", Thema::Kryptografie, Grad::Basic, 5));
        let runde = stelle_runde_zusammen(&alle, &stand, 200, 1);
        assert_eq!(runde.len(), 10);
        let faellige: Vec<String> = runde.into_iter().filter(|id| id.starts_with('f')).collect();
        assert_eq!(menge(&faellige), menge(&aelteste(5)));
    }

    #[test]
    fn ohne_neue_fuellen_faellige_die_runde() {
        let (alle, stand) = fuenfzehn_faellige();
        let runde = stelle_runde_zusammen(&alle, &stand, 200, 1);
        assert_eq!(runde.len(), 10);
        assert_eq!(menge(&runde), menge(&aelteste(10)));
    }

    #[test]
    fn freie_plaetze_gehen_zuerst_an_faellige() {
        // Nur ein Thema hat Neues: 5 fällige + 3 neue, die letzten 2 Plätze gehen an fällige.
        let (mut alle, stand) = fuenfzehn_faellige();
        alle.extend(fragen("n", Thema::Netzwerk, Grad::Basic, 5));
        let runde = stelle_runde_zusammen(&alle, &stand, 200, 1);
        assert_eq!(runde.len(), 10);
        let faellige: Vec<String> = runde.into_iter().filter(|id| id.starts_with('f')).collect();
        assert_eq!(menge(&faellige), menge(&aelteste(7)));
    }

    #[test]
    fn nur_offene_felder() {
        let mut alle = fragen("a", Thema::Computer, Grad::Basic, 2);
        alle.extend(fragen("b", Thema::Computer, Grad::Advanced, 5));
        let runde = stelle_runde_zusammen(&alle, &Lernstand::leer(), 10, 1);
        assert_eq!(menge(&runde), menge(&ids(&["a0", "a1"])));
    }

    #[test]
    fn hoechstens_drei_neue_pro_thema() {
        let mut alle = Vec::new();
        for thema in Thema::ALLE {
            alle.extend(fragen(thema.kennung(), thema, Grad::Basic, 10));
        }
        let runde = stelle_runde_zusammen(&alle, &Lernstand::leer(), 10, 3);
        assert_eq!(runde.len(), 10);
        for thema in Thema::ALLE {
            let n = runde.iter().filter(|id| id.starts_with(thema.kennung())).count();
            assert!(n <= NEUE_PRO_THEMA, "{} kommt {n} mal vor", thema.kennung());
        }
    }

    #[test]
    fn grenze_kuerzt_nicht() {
        // Nur Bitcoin Core hat neue Fragen, alle anderen sind gesehen und nicht fällig.
        let mut alle = fragen("b", Thema::BitcoinCore, Grad::Basic, 10);
        let mut stand = Lernstand::leer();
        for thema in [Thema::Computer, Thema::Netzwerk, Thema::Cybersecurity, Thema::Kryptografie] {
            let f = fragen(thema.kennung(), thema, Grad::Basic, 2);
            for x in &f {
                setze(&mut stand, &x.id, 3, 99);
            }
            alle.extend(f);
        }
        assert_eq!(stelle_runde_zusammen(&alle, &stand, 10, 1).len(), 10);

        // Netzwerk 1 neu, Computer 12 neu: 1 + 9.
        let mut alle = fragen("n", Thema::Netzwerk, Grad::Basic, 1);
        alle.extend(fragen("c", Thema::Computer, Grad::Basic, 12));
        let runde = stelle_runde_zusammen(&alle, &Lernstand::leer(), 10, 1);
        assert_eq!(runde.len(), 10);
        assert!(runde.contains(&"n0".to_string()));
        assert_eq!(runde.iter().filter(|id| id.starts_with('c')).count(), 9);
    }

    #[test]
    fn zufaellig_aber_reproduzierbar() {
        let mut alle = Vec::new();
        for thema in Thema::ALLE {
            alle.extend(fragen(thema.kennung(), thema, Grad::Basic, 10));
        }
        let stand = Lernstand::leer();
        assert_eq!(stelle_runde_zusammen(&alle, &stand, 10, 5), stelle_runde_zusammen(&alle, &stand, 10, 5));
        let erste: std::collections::HashSet<String> =
            (0..20).map(|seed| stelle_runde_zusammen(&alle, &stand, 10, seed)[0].clone()).collect();
        assert!(erste.len() >= 2, "alle Seeds beginnen gleich");
    }

    #[test]
    fn runde_ignoriert_unbekannte_ids() {
        let alle = fragen("a", Thema::Computer, Grad::Basic, 1);
        let mut stand = Lernstand::leer();
        setze(&mut stand, "geloescht", 1, 1);
        assert_eq!(stelle_runde_zusammen(&alle, &stand, 10, 1), ids(&["a0"]));
    }

    #[test]
    fn runde_leer_wenn_nichts_da() {
        let alle = fragen("a", Thema::Computer, Grad::Basic, 2);
        let mut stand = Lernstand::leer();
        setze(&mut stand, "a0", 1, 15);
        setze(&mut stand, "a1", 2, 12);
        setze(&mut stand, "geloescht", 1, 11);
        assert!(stelle_runde_zusammen(&alle, &stand, 10, 1).is_empty());
        assert_eq!(naechste_faelligkeit(&stand, &alle), Some(12));
        assert_eq!(naechste_faelligkeit(&Lernstand::leer(), &alle), None);
    }

    #[test]
    fn posten_tragen_verschiedene_seeds() {
        let mut runde = Runde::neu(ids(&["A", "B", "C"]), 42);
        let mut seeds = Vec::new();
        for i in 0..3 {
            let p = runde.aktuell().unwrap();
            assert_eq!(p.seed, ableiten(42, i));
            seeds.push(p.seed);
            runde.beantworte(true);
        }
        seeds.sort();
        seeds.dedup();
        assert_eq!(seeds.len(), 3);
    }

    #[test]
    fn wiederholung_hat_neuen_seed() {
        let mut runde = Runde::neu(ids(&["A", "B"]), 42);
        let erst = runde.aktuell().unwrap().seed;
        runde.beantworte(false);
        runde.beantworte(true); // B
        let wdh = runde.aktuell().unwrap();
        assert!(wdh.ist_wiederholung);
        assert_eq!(wdh.seed, ableiten(erst, 1));
        assert_ne!(wdh.seed, erst);
    }

    #[test]
    fn falsch_kommt_nach_drei_wieder() {
        let mut runde = Runde::neu(ids(&["A", "B", "C", "D", "E", "F"]), 7);
        let gezeigt = spiele(&mut runde, &["A"], &[]);
        assert_eq!(gezeigt, ids(&["A", "B", "C", "D", "A'", "E", "F"]));
    }

    #[test]
    fn wiederholung_bei_kurzer_runde_ans_ende() {
        let mut runde = Runde::neu(ids(&["A", "B"]), 7);
        assert_eq!(spiele(&mut runde, &["A"], &[]), ids(&["A", "B", "A'"]));
        let mut einzeln = Runde::neu(ids(&["A"]), 7);
        assert_eq!(spiele(&mut einzeln, &["A"], &[]), ids(&["A", "A'"]));
    }

    #[test]
    fn nur_eine_wiederholung() {
        let mut runde = Runde::neu(ids(&["A", "B"]), 7);
        assert_eq!(spiele(&mut runde, &["A"], &["A"]), ids(&["A", "B", "A'"]));
    }

    #[test]
    fn zusammenfassung_nur_erstversuche() {
        let mut runde = Runde::neu(ids(&["A", "B"]), 7);
        spiele(&mut runde, &["A"], &[]);
        assert_eq!(runde.zusammenfassung(), (1, 2, ids(&["A"])));
    }

    #[test]
    fn leere_runde() {
        let mut runde = Runde::neu(vec![], 7);
        assert!(runde.aktuell().is_none());
        assert!(!runde.beantworte(true));
        assert_eq!(runde.zusammenfassung(), (0, 0, vec![]));
    }
}
