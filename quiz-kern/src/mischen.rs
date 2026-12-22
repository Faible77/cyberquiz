//! Reihenfolgen mischen, damit man Inhalte lernt und nicht Positionen.
//!
//! Der Zufall kommt von außen als Startwert (`seed`): Im Browser ist das eine
//! Zufallszahl, im Test eine feste Zahl. So sind Tests immer gleich.

use crate::zufall::Zufall;

/// Mischt die Liste an Ort und Stelle (Fisher-Yates-Verfahren).
/// `&mut [T]` heißt: eine veränderbare Leihgabe einer Liste mit Elementen beliebigen Typs `T`.
pub fn mische<T>(liste: &mut [T], seed: u64) {
    let mut zufall = Zufall::neu(seed);
    // Von hinten nach vorn: Jede Position tauscht mit einer zufälligen davor (oder sich selbst).
    for i in (1..liste.len()).rev() {
        let j = zufall.zwischen(0, i as u64) as usize;
        liste.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mische_ist_deterministisch_und_vollstaendig() {
        let original: Vec<u32> = (0..20).collect();
        let mut a = original.clone();
        let mut b = original.clone();
        mische(&mut a, 42);
        mische(&mut b, 42);
        assert_eq!(a, b, "gleicher Seed → gleiche Reihenfolge");
        assert_ne!(a, original, "es wurde tatsächlich gemischt");
        let mut sortiert = a.clone();
        sortiert.sort();
        assert_eq!(sortiert, original, "nichts verloren, nichts doppelt");
    }

    /// Startwerte aus dem Browser (Kommazahl × 2⁶⁴) haben unten immer 11 Null-Bits.
    /// Trotzdem muss jede Position etwa gleich oft vorkommen.
    #[test]
    fn verteilung_auch_bei_schwachen_startwerten() {
        let mut zaehler = [0u32; 4];
        for k in 1..=4000u64 {
            let mut liste = [0, 1, 2, 3];
            mische(&mut liste, k.wrapping_mul(0x9E37_79B9) << 11);
            let position = liste.iter().position(|&x| x == 0).unwrap();
            zaehler[position] += 1;
        }
        for anzahl in zaehler {
            assert!((800..=1200).contains(&anzahl), "ungleich verteilt: {zaehler:?}");
        }
    }

    #[test]
    fn seed_null_funktioniert() {
        let mut v = vec![1, 2, 3, 4, 5];
        mische(&mut v, 0);
        v.sort();
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn leer_und_einzeln() {
        let mut leer: Vec<u8> = vec![];
        mische(&mut leer, 7);
        let mut eins = vec![9];
        mische(&mut eins, 7);
        assert_eq!(eins, vec![9]);
    }
}
